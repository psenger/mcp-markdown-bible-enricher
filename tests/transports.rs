use std::{process::Stdio, time::Duration};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
    response::Response,
};
use mcp_markdown_bible_enricher::server::http_router;
use rmcp::transport::streamable_http_server::StreamableHttpServerConfig;
use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::Command,
    time::timeout,
};
use tower::ServiceExt;

const PROTOCOL: &str = "2025-06-18";
const TIMEOUT: Duration = Duration::from_secs(10);
const BINARY: &str = env!("CARGO_BIN_EXE_mcp-markdown-bible-enricher");
const SERVER_NAME: &str = "mcp-markdown-bible-enricher";

fn initialize() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": PROTOCOL,
            "capabilities": {},
            "clientInfo": {"name": "rust-transport-test", "version": "1"}
        }
    })
}

fn initialized() -> Value {
    json!({"jsonrpc":"2.0","method":"notifications/initialized"})
}

fn list_tools() -> Value {
    json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
}

fn list_prompts() -> Value {
    json!({"jsonrpc":"2.0","id":3,"method":"prompts/list"})
}

fn get_prompt(id: u8, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"prompts/get","params":{"name":name,"arguments":arguments}})
}

fn call_tool(id: u8, name: &str, arguments: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":arguments}})
}

fn assert_initialize(response: &Value) {
    assert_eq!(response["result"]["protocolVersion"], PROTOCOL);
    assert_eq!(response["result"]["serverInfo"]["name"], SERVER_NAME);
    assert!(response["result"]["capabilities"]["tools"].is_object());
    assert!(response["result"]["capabilities"]["prompts"].is_object());
}

fn assert_tool_list(response: &Value) {
    let tools = response["result"]["tools"].as_array().unwrap();
    let mut names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["bible_enrich_file", "bible_enrich_markdown"]);
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object");
        assert!(tool["title"].is_string());
    }
}

fn tool_text(response: &Value) -> &str {
    let result = &response["result"];
    assert_ne!(result["isError"], true, "{response}");
    let blocks = result["content"].as_array().expect("MCP text result");
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["type"], "text");
    blocks[0]["text"].as_str().unwrap()
}

#[tokio::test]
async fn stdio_discovers_tools_and_prompts_calls_both_tools_and_exits_on_eof() {
    let temp = tempfile::tempdir().unwrap();
    let input_path = temp.path().join("input.md");
    let output_path = temp.path().join("output.md");
    std::fs::write(&input_path, "Read John 3:16 and CCC 528.").unwrap();

    timeout(TIMEOUT, async {
        let mut child = Command::new(BINARY)
            .kill_on_drop(true)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();

        let requests = [
            initialize(),
            initialized(),
            list_tools(),
            list_prompts(),
            get_prompt(4, "bible_enrich_document", json!({"markdown": "John 3:16"})),
            get_prompt(5, "help", json!({})),
            call_tool(
                6,
                "bible_enrich_markdown",
                json!({"markdown": "Read John 3:16 and CCC 313."}),
            ),
            call_tool(
                7,
                "bible_enrich_file",
                json!({
                    "input_path": input_path.to_str().unwrap(),
                    "output_path": output_path.to_str().unwrap()
                }),
            ),
        ];

        for request in requests {
            stdin
                .write_all(format!("{request}\n").as_bytes())
                .await
                .unwrap();
            if let Some(id) = request["id"].as_u64() {
                let line = stdout.next_line().await.unwrap().expect("MCP response");
                let response: Value =
                    serde_json::from_str(&line).expect("stdout contains JSON-RPC");
                assert_eq!(response["id"], id);
                match id {
                    1 => assert_initialize(&response),
                    2 => assert_tool_list(&response),
                    3 => {
                        let prompts = response["result"]["prompts"].as_array().unwrap();
                        let mut names: Vec<_> = prompts
                            .iter()
                            .map(|p| p["name"].as_str().unwrap())
                            .collect();
                        names.sort_unstable();
                        assert_eq!(names, ["bible_enrich_document", "help"]);
                    }
                    4 => {
                        let text = response["result"]["messages"][0]["content"]["text"]
                            .as_str()
                            .unwrap();
                        assert!(text.contains("bible_enrich_markdown"));
                        assert!(text.contains("John 3:16"));
                    }
                    5 => {
                        let text = response["result"]["messages"][0]["content"]["text"]
                            .as_str()
                            .unwrap();
                        assert!(text.contains("Bible Enrichment MCP Server"));
                        assert!(text.contains("bible_enrich_file"));
                    }
                    6 => {
                        let text = tool_text(&response);
                        assert!(text.contains("[John 3:16]"));
                        assert!(text.contains("[[John-03#v16]]"));
                        assert!(text.contains("[CCC 313]"));
                    }
                    7 => {
                        let text = tool_text(&response);
                        assert!(text.contains("Enriched and saved to:"));
                        let written = std::fs::read_to_string(&output_path).unwrap();
                        assert!(written.contains("[John 3:16]"));
                        assert!(written.contains("[CCC 528]"));
                    }
                    _ => unreachable!(),
                }
            }
        }
        drop(stdin);
        assert!(child.wait().await.unwrap().success());
        assert!(stdout.next_line().await.unwrap().is_none());
    })
    .await
    .expect("stdio session finished");
}

#[tokio::test]
async fn stdio_exits_cleanly_when_stdin_is_already_closed() {
    let mut child = Command::new(BINARY)
        .kill_on_drop(true)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    assert!(
        timeout(TIMEOUT, child.wait())
            .await
            .unwrap()
            .unwrap()
            .success()
    );
}

#[tokio::test]
async fn executable_reports_help_version_and_invalid_configuration() {
    timeout(TIMEOUT, async {
        for (argument, expected) in [
            ("--help", "[--http]"),
            ("--version", env!("CARGO_PKG_VERSION")),
        ] {
            let result = Command::new(BINARY).arg(argument).output().await.unwrap();
            assert!(result.status.success());
            let output = String::from_utf8(result.stdout).unwrap();
            assert!(output.contains(SERVER_NAME) && output.contains(expected));
        }

        let result = Command::new(BINARY)
            .arg("--unknown")
            .output()
            .await
            .unwrap();
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("Unknown arguments")
        );

        let result = Command::new(BINARY)
            .arg("--http")
            .env_remove("MCP_BIND_ADDRESS")
            .env("PORT", "invalid")
            .output()
            .await
            .unwrap();
        assert!(!result.status.success());
        assert!(
            String::from_utf8(result.stderr)
                .unwrap()
                .contains("InvalidDigit")
        );
    })
    .await
    .expect("executable reports argument and configuration results");
}

#[cfg(unix)]
#[tokio::test]
async fn http_executable_serves_loopback_and_shuts_down_on_sigterm() {
    timeout(TIMEOUT, async {
        let mut child = Command::new(BINARY)
            .arg("--http")
            .env_remove("MCP_BIND_ADDRESS")
            .env("PORT", "0")
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let mut stderr = BufReader::new(child.stderr.take().unwrap()).lines();
        let ready = stderr
            .next_line()
            .await
            .unwrap()
            .expect("HTTP listen address");
        let address = ready
            .strip_prefix(&format!("{SERVER_NAME} listening at http://"))
            .and_then(|rest| rest.strip_suffix("/mcp"))
            .unwrap_or_else(|| panic!("Unexpected HTTP startup: {ready}"));
        assert!(address.starts_with("127.0.0.1:"));

        let mut connection = tokio::net::TcpStream::connect(address).await.unwrap();
        let body = initialize().to_string();
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        connection.write_all(request.as_bytes()).await.unwrap();
        let mut response = String::new();
        connection.read_to_string(&mut response).await.unwrap();
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        let event = response
            .lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .find(|data| !data.trim().is_empty())
            .expect("JSON-RPC SSE event");
        assert_initialize(&serde_json::from_str(event).unwrap());

        let signal = Command::new("kill")
            .args(["-TERM", &child.id().unwrap().to_string()])
            .status()
            .await
            .unwrap();
        assert!(signal.success());
        assert!(child.wait().await.unwrap().success());
    })
    .await
    .expect("HTTP executable initializes and exits cleanly after SIGTERM");
}

async fn http(
    app: &Router,
    method: Method,
    path: &str,
    session: Option<&str>,
    body: Body,
) -> Response {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("host", "localhost")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream");
    if let Some(session) = session {
        request = request
            .header("mcp-session-id", session)
            .header("mcp-protocol-version", PROTOCOL);
    }
    app.clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap()
}

async fn rpc_http(app: &Router, session: Option<&str>, message: Value) -> Response {
    http(
        app,
        Method::POST,
        "/mcp",
        session,
        Body::from(message.to_string()),
    )
    .await
}

async fn sse_payload(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    let body = timeout(TIMEOUT, to_bytes(response.into_body(), 1024 * 1024))
        .await
        .unwrap()
        .unwrap();
    let event = std::str::from_utf8(&body)
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .find(|data| !data.trim().is_empty())
        .expect("JSON-RPC SSE event");
    serde_json::from_str(event.trim()).unwrap()
}

#[tokio::test]
async fn http_initializes_routes_sessions_and_terminates_them() {
    timeout(TIMEOUT, async {
        let config = StreamableHttpServerConfig::default();
        let cancellation = config.cancellation_token.clone();
        let app = http_router(config);

        let response = rpc_http(&app, None, initialize()).await;
        let session = response.headers()["mcp-session-id"]
            .to_str()
            .unwrap()
            .to_owned();
        assert_initialize(&sse_payload(response).await);
        assert_eq!(
            rpc_http(&app, Some(&session), initialized()).await.status(),
            StatusCode::ACCEPTED
        );

        assert_tool_list(&sse_payload(rpc_http(&app, Some(&session), list_tools()).await).await);

        let result = rpc_http(
            &app,
            Some(&session),
            call_tool(
                3,
                "bible_enrich_markdown",
                json!({"markdown": "Genesis 1:1"}),
            ),
        )
        .await;
        let text = tool_text(&sse_payload(result).await).to_owned();
        assert!(text.contains("[Genesis 1:1]"));
        assert!(text.contains("[[Gen-01#v1]]"));

        let missing_file = rpc_http(
            &app,
            Some(&session),
            call_tool(
                4,
                "bible_enrich_file",
                json!({"input_path": "/nonexistent/path/file.md"}),
            ),
        )
        .await;
        let err_response = sse_payload(missing_file).await;
        assert_eq!(err_response["result"]["isError"], true);

        let relative_input = rpc_http(
            &app,
            Some(&session),
            call_tool(
                5,
                "bible_enrich_file",
                json!({"input_path": "relative/file.md"}),
            ),
        )
        .await;
        assert_eq!(sse_payload(relative_input).await["result"]["isError"], true);

        let temp = tempfile::tempdir().unwrap();
        let in_place = temp.path().join("in_place.md");
        std::fs::write(&in_place, "Read John 3:16.").unwrap();

        let relative_output = rpc_http(
            &app,
            Some(&session),
            call_tool(
                6,
                "bible_enrich_file",
                json!({
                    "input_path": in_place.to_str().unwrap(),
                    "output_path": "relative/out.md"
                }),
            ),
        )
        .await;
        assert_eq!(
            sse_payload(relative_output).await["result"]["isError"],
            true
        );

        let bad_output_dir = rpc_http(
            &app,
            Some(&session),
            call_tool(
                7,
                "bible_enrich_file",
                json!({
                    "input_path": in_place.to_str().unwrap(),
                    "output_path": "/nonexistent/dir/out.md"
                }),
            ),
        )
        .await;
        assert_eq!(sse_payload(bad_output_dir).await["result"]["isError"], true);

        let overwrite = rpc_http(
            &app,
            Some(&session),
            call_tool(
                8,
                "bible_enrich_file",
                json!({"input_path": in_place.to_str().unwrap()}),
            ),
        )
        .await;
        assert!(tool_text(&sse_payload(overwrite).await).contains("Enriched and saved to:"));
        assert!(
            std::fs::read_to_string(&in_place)
                .unwrap()
                .contains("[John 3:16]")
        );

        let dir_as_input = rpc_http(
            &app,
            Some(&session),
            call_tool(
                10,
                "bible_enrich_file",
                json!({"input_path": temp.path().to_str().unwrap()}),
            ),
        )
        .await;
        assert_eq!(sse_payload(dir_as_input).await["result"]["isError"], true);

        let unknown_prompt = rpc_http(
            &app,
            Some(&session),
            get_prompt(9, "does_not_exist", json!({})),
        )
        .await;
        assert!(sse_payload(unknown_prompt).await["error"].is_object());

        let deleted = http(&app, Method::DELETE, "/mcp", Some(&session), Body::empty()).await;
        assert!(deleted.status().is_success());
        cancellation.cancel();
    })
    .await
    .expect("HTTP session finished");
}

#[tokio::test]
async fn http_rejects_foreign_host_or_browser_origin() {
    let app = http_router(StreamableHttpServerConfig::default());
    for (host, origin) in [
        ("example.com", "http://localhost"),
        ("localhost", "https://example.com"),
    ] {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/mcp")
            .header("host", host)
            .header("origin", origin)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .body(Body::from(initialize().to_string()))
            .unwrap();
        assert_eq!(
            app.clone().oneshot(request).await.unwrap().status(),
            StatusCode::FORBIDDEN
        );
    }
}
