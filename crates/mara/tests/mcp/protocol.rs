//! The MCP lifecycle, as clients with the `initialize` handshake speak it, and the tool list.

use serde_json::{Value, json};

use crate::{Dir, Server, tool_result, usage};

/// The CLI operations that are no tools: `code add`, `code update`, `results read`, the daemon's control, the
/// server itself and the agent guide.
const NOT_TOOLS: [&str; 8] = [
    "code add",
    "code update",
    "results read",
    "daemon status",
    "daemon start",
    "daemon stop",
    "mcp",
    "prime",
];

/// The document operations exposed as MCP tools, sorted.
pub const TOOLS: [&str; 24] = [
    "get",
    "item_create",
    "item_delete",
    "item_list",
    "item_move",
    "item_rename",
    "item_update",
    "item_validate",
    "project_convert",
    "project_fix",
    "project_init",
    "project_validate",
    "query_execute",
    "query_gate",
    "query_list",
    "query_report",
    "query_view",
    "relation_add",
    "relation_list",
    "relation_remove",
    "schema_get",
    "schema_list",
    "schema_validate",
    "search",
];

/// The names of `tools`, sorted.
pub fn tool_names(tools: &[Value]) -> Vec<&str> {
    let mut names: Vec<&str> = (tools.iter())
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn initialize_answers_with_the_requested_version_or_the_latest() {
    let dir = Dir::new();
    for (requested, answered) in [
        ("2025-11-25", "2025-11-25"),
        ("2025-06-18", "2025-06-18"),
        ("2025-03-26", "2025-03-26"),
        ("2024-11-05", "2024-11-05"),
        ("2099-01-01", "2025-11-25"),
    ] {
        let mut server = Server::spawn(&dir.root(), &[]);
        let response = server.request(
            "initialize",
            json!({"protocolVersion": requested, "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}),
        );
        let result = &response["result"];
        assert_eq!(result["protocolVersion"], answered, "{response}");
        assert_eq!(result["capabilities"], json!({"tools": {}}), "{response}");
        assert_eq!(result["serverInfo"]["name"], "mara");
        assert_eq!(
            result["serverInfo"]["version"],
            crate::binary_version::mara_version()
        );
        let (status, _) = server.finish();
        assert!(status.success());
    }
}

/// A client of the 2026-07-28 revision opens no session: it discovers the server and sends its
/// version and capabilities with every request. It gets the same tools and results.
#[test]
fn a_client_without_the_initialize_handshake_gets_the_same_tools_and_results() {
    let dir = crate::engineering_project();
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "t", "version": "1"},
    });
    let mut modern = Server::spawn(&dir.root(), &[]);
    let discovered = modern.request("server/discover", json!({"_meta": meta}));
    let versions = &discovered["result"]["supportedVersions"];
    for version in ["2026-07-28", "2025-11-25", "2024-11-05"] {
        assert!(
            versions.as_array().unwrap().contains(&json!(version)),
            "{discovered}"
        );
    }
    let listed = modern.request("tools/list", json!({"_meta": meta}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    let mut legacy = Server::start(&dir.root(), &[]);
    assert_eq!(tools, &legacy.tools());
    for (tool, arguments) in [
        ("item_list", json!({})),
        ("get", json!({"node": "REQ-COLD-READ-TIME"})),
        ("get", json!({"node": "REQ-NOPE"})),
    ] {
        let params = json!({"name": tool, "arguments": arguments, "_meta": meta});
        let mut response = modern.request("tools/call", params);
        // This revision marks a finished result, and says nothing else that the others do not.
        let marker = response["result"]
            .as_object_mut()
            .and_then(|result| result.remove("resultType"));
        assert_eq!(marker, Some(json!("complete")), "{response}");
        let call = legacy.call(tool, arguments);
        assert_eq!(tool_result(&response), (call.text, call.is_error));
    }
    assert!(modern.finish().0.success());
    assert!(legacy.finish().0.success());
}

/// The protocol errors this server makes, for an unknown tool and malformed arguments. `ping`
/// shows that the session still works after them.
#[test]
fn an_unknown_tool_is_a_protocol_error() {
    let dir = Dir::new();
    let mut server = Server::start(&dir.root(), &[]);
    let unknown = server.request(
        "tools/call",
        json!({"name": "no_such_tool", "arguments": {}}),
    );
    assert_eq!(unknown["error"]["code"], -32602, "{unknown}");
    assert!(
        unknown["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no_such_tool")
    );
    let malformed = server.request("tools/call", json!({"name": "item_list", "arguments": []}));
    assert!(malformed["error"]["code"].is_i64(), "{malformed}");
    assert_eq!(server.request("ping", json!({}))["result"], json!({}));
    // The session goes on.
    assert_eq!(server.tools().len(), TOOLS.len());
    let (status, stats) = server.finish();
    assert!(status.success());
    assert_eq!(stats, crate::no_work());
}

/// One tool per document operation, and each tool's parameters are the arguments and options of
/// its CLI operation, as the CLI's usage lists them.
#[test]
fn every_document_operation_is_a_tool_with_its_arguments_and_options() {
    let dir = Dir::new();
    let mut server = Server::start(&dir.root(), &[]);
    let tools = server.tools();
    assert_eq!(tool_names(&tools), TOOLS);
    let usages = usage();
    let served: Vec<_> = usages
        .iter()
        .filter(|usage| !NOT_TOOLS.contains(&usage.words.join(" ").as_str()))
        .map(|usage| (usage.words.join("_"), usage))
        .collect();
    assert_eq!(served.len(), TOOLS.len(), "{served:?}");
    for (name, usage) in served {
        let tool = tools
            .iter()
            .find(|tool| tool["name"] == name.as_str())
            .unwrap();
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{tool}");
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false, "{tool}");
        let properties = schema["properties"].as_object().unwrap();
        let mut keys: Vec<&str> = properties.keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut declared: Vec<&str> = (usage.arguments.iter())
            .chain(usage.options.iter().map(|(name, _)| name))
            .map(String::as_str)
            // A file of the CLI's caller (ADR-OUTPUT-CLI-ONLY).
            .filter(|name| *name != "output")
            .chain(["project"])
            .collect();
        declared.sort_unstable();
        assert_eq!(keys, declared, "{name}");
        let required: Vec<&str> = schema.get("required").map_or(Vec::new(), |required| {
            required
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r.as_str().unwrap())
                .collect()
        });
        for argument in &usage.arguments {
            assert_eq!(properties[argument]["type"], "string", "{name} {argument}");
            assert!(required.contains(&argument.as_str()), "{name} {argument}");
        }
        for (option, repeatable) in &usage.options {
            if option == "output" {
                continue;
            }
            let property = &properties[option];
            assert!(property["description"].is_string(), "{name} {option}");
            // The inputs of a request: an object from each input's name to one value or to its
            // rows.
            if option == "input" {
                assert!(*repeatable, "{name} {option}");
                assert_eq!(property["type"], "object", "{name} {option}");
                let value = &property["additionalProperties"]["anyOf"];
                assert_eq!(
                    value,
                    &json!([
                        {"type": "string"},
                        {"type": "array", "items": {"type": ["array", "string", "integer"]}},
                    ]),
                    "{name} {option}"
                );
                continue;
            }
            let kind = match *repeatable {
                true => {
                    assert_eq!(property["type"], "array", "{name} {option}");
                    &property["items"]["type"]
                }
                false => &property["type"],
            };
            let integer = option == "limit" || option == "line";
            assert_eq!(
                kind,
                if integer { "integer" } else { "string" },
                "{name} {option}"
            );
        }
        let options_required: Vec<&&str> = required
            .iter()
            .filter(|name| !usage.arguments.iter().any(|argument| argument == *name))
            .collect();
        let expected: Vec<&&str> = match name.as_str() {
            "item_create" => vec![&"title", &"body"],
            "query_gate" | "query_report" => vec![&"id"],
            _ => Vec::new(),
        };
        assert_eq!(options_required, expected, "{name}");
    }
    assert!(server.finish().0.success());
    // Bound to a project, no tool takes one.
    let mut bound = Server::start(&dir.root(), &["--project", "."]);
    let tools = bound.tools();
    assert_eq!(tool_names(&tools), TOOLS);
    for tool in tools {
        assert!(
            tool["inputSchema"]["properties"].get("project").is_none(),
            "{tool}"
        );
    }
    assert!(bound.finish().0.success());
}
