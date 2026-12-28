use std::path::{Path, PathBuf};

use axum::Router;
use rmcp::{
    ErrorData as McpError, RoleServer, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{
        CallToolResult, ContentBlock, GetPromptRequestParams, GetPromptResponse, GetPromptResult,
        Implementation, ListPromptsResult, PaginatedRequestParams, Prompt, PromptArgument,
        PromptMessage, Role, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{config::load_config, enrichment::enrich_markdown};

const SERVER_NAME: &str = env!("CARGO_PKG_NAME");
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize, JsonSchema)]
struct EnrichMarkdownRequest {
    /// The full Markdown document to enrich with Bible and CCC links
    markdown: String,
}

#[derive(Deserialize, JsonSchema)]
struct EnrichFileRequest {
    /// Absolute path to the Markdown file to enrich
    input_path: String,
    /// Absolute path to write the enriched file (defaults to overwriting input_path)
    output_path: Option<String>,
}

#[derive(Clone)]
pub struct BibleEnricherServer {
    tool_router: ToolRouter<Self>,
}

impl Default for BibleEnricherServer {
    fn default() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

pub fn http_router(config: StreamableHttpServerConfig) -> Router {
    let service = StreamableHttpService::new(
        || Ok(BibleEnricherServer::default()),
        LocalSessionManager::default().into(),
        config.enforce_origin_validation(),
    );
    Router::new().route_service("/mcp", service)
}

/// Validate and resolve a file path for `bible_enrich_file`.
///
/// Rejects null bytes and relative paths. When `allowed_roots` is non-empty,
/// canonicalizes each root (failing closed on error) and requires the resolved
/// target path to live inside at least one allowed root.
pub fn resolve_allowed_path(
    raw: &str,
    allowed_roots: &[PathBuf],
    must_exist: bool,
) -> Result<PathBuf, String> {
    if raw.contains('\0') {
        return Err("Path must not contain null bytes".to_owned());
    }
    let candidate = Path::new(raw);
    if !candidate.is_absolute() {
        return Err(format!("Path must be absolute: {raw}"));
    }
    if allowed_roots.is_empty() {
        return Ok(candidate.to_path_buf());
    }

    let canonical_target = if must_exist {
        candidate.canonicalize().map_err(|err| format!("{err}"))?
    } else if candidate.exists() {
        candidate.canonicalize().map_err(|err| format!("{err}"))?
    } else {
        let parent = candidate
            .parent()
            .ok_or_else(|| format!("Output path has no parent directory: {raw}"))?;
        let file_name = candidate
            .file_name()
            .ok_or_else(|| format!("Output path has no file name: {raw}"))?;
        parent
            .canonicalize()
            .map_err(|err| format!("{err}"))?
            .join(file_name)
    };

    for root in allowed_roots {
        let canonical_root = root.canonicalize().map_err(|err| {
            format!(
                "Invalid BIBLE_ALLOWED_ROOTS entry '{}': {err}",
                root.display()
            )
        })?;
        if canonical_target.starts_with(&canonical_root) {
            return Ok(canonical_target);
        }
    }

    Err(format!(
        "Path is outside allowed roots (BIBLE_ALLOWED_ROOTS): {raw}"
    ))
}

#[tool_router]
impl BibleEnricherServer {
    #[tool(
        name = "bible_enrich_markdown",
        title = "Enrich Markdown with Bible & CCC Links",
        description = "Enrich Markdown with Bible Gateway links and CCC Catechism references.\n\nFor every Bible reference found (e.g. \"Genesis 1:1\", \"1 Samuel 16:1, 16:4-13\"):\n  - Wraps it in a Bible Gateway link (NRSVCE by default, configurable)\n  - Appends an Obsidian wiki-link for vault cross-referencing\n\nFor every CCC reference found (e.g. \"CCC 528\", \"CCC 528-530, 610-612\"):\n  - Wraps it in a Catholic Cross Reference link\n\nSupports all 73 books of the Catholic Bible (including deuterocanonical books).\nThe tool operates deterministically via regex — no LLM guessing.\nPass the entire markdown document as input and receive the enriched version."
    )]
    async fn bible_enrich_markdown(
        &self,
        Parameters(request): Parameters<EnrichMarkdownRequest>,
    ) -> CallToolResult {
        let result = tokio::task::spawn_blocking(move || enrich_markdown(&request.markdown)).await;
        match result {
            Ok(enriched) => CallToolResult::success(vec![ContentBlock::text(enriched)]),
            Err(err) => CallToolResult::error(vec![ContentBlock::text(format!(
                "Error enriching markdown: {err}"
            ))]),
        }
    }

    #[tool(
        name = "bible_enrich_file",
        title = "Enrich Markdown File",
        description = "Read a Markdown file, enrich it with Bible Gateway and CCC links, and write the result.\n\nSame enrichment as bible_enrich_markdown, but operates on file paths.\nIf no output_path is provided, the input file is overwritten in place.\n\nNote: File must be UTF-8 encoded. Large files (>10MB) may cause performance issues."
    )]
    async fn bible_enrich_file(
        &self,
        Parameters(request): Parameters<EnrichFileRequest>,
    ) -> CallToolResult {
        let allowed_roots = load_config().allowed_roots;
        let input_path = match resolve_allowed_path(&request.input_path, &allowed_roots, true) {
            Ok(path) => path,
            Err(err) => {
                return CallToolResult::error(vec![ContentBlock::text(format!("Error: {err}"))]);
            }
        };

        let raw = match tokio::fs::read_to_string(&input_path).await {
            Ok(content) => content,
            Err(err) => {
                return CallToolResult::error(vec![ContentBlock::text(format!("Error: {err}"))]);
            }
        };

        let enriched = match tokio::task::spawn_blocking(move || enrich_markdown(&raw)).await {
            Ok(content) => content,
            Err(err) => {
                return CallToolResult::error(vec![ContentBlock::text(format!("Error: {err}"))]);
            }
        };

        let dest = match request.output_path {
            Some(ref out) => match resolve_allowed_path(out, &allowed_roots, false) {
                Ok(path) => path,
                Err(err) => {
                    return CallToolResult::error(vec![ContentBlock::text(format!(
                        "Error: {err}"
                    ))]);
                }
            },
            None => input_path,
        };

        match tokio::fs::write(&dest, enriched).await {
            Ok(()) => CallToolResult::success(vec![ContentBlock::text(format!(
                "Enriched and saved to: {}",
                dest.display()
            ))]),
            Err(err) => CallToolResult::error(vec![ContentBlock::text(format!("Error: {err}"))]),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for BibleEnricherServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new(SERVER_NAME, SERVER_VERSION))
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        let mut markdown_arg = PromptArgument::new("markdown");
        markdown_arg.description = Some("The markdown to enrich".to_owned());
        markdown_arg.required = Some(true);

        Ok(ListPromptsResult {
            prompts: vec![
                Prompt::new(
                    "bible_enrich_document",
                    Some(
                        "Enrich markdown with Bible Gateway links, Obsidian wiki-links, and CCC Catechism references",
                    ),
                    Some(vec![markdown_arg]),
                ),
                Prompt::new(
                    "help",
                    Some("Show available Bible enrichment tools and how to use them"),
                    None,
                ),
            ],
            ..Default::default()
        })
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, McpError> {
        match request.name.as_str() {
            "bible_enrich_document" => {
                let markdown = request
                    .arguments
                    .as_ref()
                    .and_then(|args| args.get("markdown"))
                    .and_then(|v| v.as_str())
                    .unwrap_or_default();
                let text = format!(
                    "Please use the bible_enrich_markdown tool to add Bible Gateway links, Obsidian wiki-links, and CCC Catechism links to the following document:\n\n{markdown}"
                );
                Ok(GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)]).into())
            }
            "help" => {
                let text = format!(
                    "Bible Enrichment MCP Server v{SERVER_VERSION}\n\n\
Available Bible Enrichment Tools:\n\n\
**bible_enrich_markdown**\n\
- Purpose: Enrich markdown text with Bible Gateway links, Obsidian wiki-links, and CCC Catechism references\n\
- Input: markdown (string)\n\
- Usage: \"Use bible_enrich_markdown to process: [your text]\"\n\
- Returns: Enriched markdown in the conversation (copy and paste it)\n\n\
**bible_enrich_file**\n\
- Purpose: Read a .md file, enrich it, and save the result\n\
- Input: input_path (required), output_path (optional)\n\
- Usage: \"Use bible_enrich_file with input_path: /path/to/file.md\"\n\
- Returns: Saves enriched file directly (overwrites input if no output path specified)\n\n\
**Configuration** (set via environment variables):\n\
- BIBLE_VERSION: Bible translation (default: NRSVCE)\n\
  NRSVCE includes deuterocanonical books (Tobit, Judith, Wisdom, Sirach, Baruch, Maccabees)\n\
  Options: NRSVCE, NABRE, NCB, ESV, NIV, KJV, etc.\n\
- OBSIDIAN_FORMAT: Wiki-link template (default: [[{{abbrev}}-{{chapter2}}#v{{verse}}]])\n\
- INCLUDE_OBSIDIAN_LINKS: true/false (default: true)\n\n\
**Example:**\n\
\"Use bible_enrich_markdown to process: John 3:16 and CCC 313\"\n\n\
**Tip:** For less verbose output, ask \"return ONLY the enriched text\" when using the tool."
                );
                Ok(GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)]).into())
            }
            other => Err(McpError::invalid_params(
                format!("Unknown prompt: {other}"),
                None,
            )),
        }
    }
}
