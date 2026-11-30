//! `daw`: the engine's actions from a terminal, and for agents over MCP.
//!
//!   daw list                     every action, from the engine's schema
//!   daw do seek beats=8          run an action
//!   daw mcp                      an MCP server on stdin/stdout (tools = actions)
//!   daw osc [port]               print the OSC the engine sends (default 9000)
//!   daw stats                    the engine's measurements (audio block times)
//!
//! Nothing here knows what the actions are. The list comes from the
//! engine's schema, and running one posts JSON to the same `/action` the UI
//! uses. DAW_ENGINE sets the engine's address (http://127.0.0.1:8191).

use std::io::{BufRead, Write};

use serde_json::{Map, Value, json};

fn engine() -> String {
    std::env::var("DAW_ENGINE").unwrap_or_else(|_| "http://127.0.0.1:8191".into())
}

/// One action, as the schema describes it.
struct Tool {
    name: String,
    description: String,
    /// The JSON Schema of its fields (without the `action` tag).
    input: Value,
}

/// The actions in the engine's schema: one per variant of the action enum.
fn tools() -> Result<Vec<Tool>, String> {
    let schema: Value = ureq::get(&format!("{}/actions", engine())).call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
    let variants = schema["oneOf"].as_array().ok_or("the engine's schema lists no actions")?;
    Ok(variants
        .iter()
        .filter_map(|variant| {
            let mut input = variant.clone();
            let tag = input["properties"].as_object_mut()?.remove("action")?;
            let name = tag["const"].as_str()?.to_owned();
            if let Some(required) = input["required"].as_array_mut() {
                required.retain(|field| field != "action");
            }
            let description = input.as_object_mut()?.remove("description").and_then(|d| d.as_str().map(String::from)).unwrap_or_default();
            Some(Tool { name, description, input })
        })
        .collect())
}

/// Run an action: `Ok` with nothing, or `Err` with the engine's reason.
fn run(action: &Value) -> Result<(), String> {
    match ureq::post(&format!("{}/action", engine())).send_json(action) {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(_, response)) => {
            let body = response.into_string().unwrap_or_default();
            Err(serde_json::from_str::<Value>(&body).map(|e| e.to_string()).unwrap_or(body))
        }
        Err(error) => Err(format!("the engine is unreachable: {error}")),
    }
}

/// `seek beats=8` as `{"action": "seek", "beats": 8.0}`.
fn action(name: &str, fields: &[String]) -> Value {
    let mut action = Map::from_iter([("action".to_owned(), json!(name))]);
    for field in fields {
        let (key, value) = field.split_once('=').unwrap_or((field, ""));
        action.insert(key.into(), value.parse::<f64>().map_or_else(|_| json!(value), |n| json!(n)));
    }
    Value::Object(action)
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            for tool in tools()? {
                let fields: Vec<&str> = tool.input["properties"].as_object().map(|p| p.keys().map(String::as_str).collect()).unwrap_or_default();
                println!("{:<10} {:<8} {}", tool.name, fields.join(","), tool.description);
            }
            Ok(())
        }
        Some("do") if args.len() >= 2 => run(&action(&args[1], &args[2..])),
        Some("mcp") => mcp(),
        Some("osc") => osc(args.get(1).and_then(|p| p.parse().ok()).unwrap_or(9000)),
        Some("stats") => {
            let stats: Value = ureq::get(&format!("{}/stats", engine())).call().map_err(|e| format!("the engine is unreachable: {e}"))?.into_json().map_err(|e| e.to_string())?;
            let number = |value: &Value| value.as_f64().unwrap_or(0.0);
            println!("{:<18} {:>8} {:>8} {:>10} {:>10} {:>10} {:>6} {:>8}", "", "load", "peak", "mean", "99% under", "longest", "over", "latency");
            for meter in stats["processors"].as_array().into_iter().flatten() {
                let s = &meter["stats"];
                println!(
                    "{:<18} {:>7.3}% {:>7.2}% {:>7.1} µs {:>7.0} µs {:>7.0} µs {:>6.0} {:>8.0}",
                    meter["name"].as_str().unwrap_or("?"),
                    number(&s["load_percent"]),
                    number(&s["peak_load_percent"]),
                    number(&s["mean_micros"]),
                    number(&s["p99_micros"]),
                    number(&s["max_micros"]),
                    number(&s["over_budget"]),
                    number(&meter["latency_frames"]),
                );
            }
            let (frames, rate) = (number(&stats["latency_frames"]), number(&stats["sample_rate"]).max(1.0));
            println!("\nblocks             {}", stats["processors"][0]["stats"]["blocks"]);
            println!("total latency      {frames} frames ({:.2} ms)", frames / rate * 1_000.0);
            println!("clips sounding     {}", stats["clips_sounding"]);
            println!("midi messages      {}", stats["midi_messages"]);
            Ok(())
        }
        _ => Err("usage: daw list | do <action> [field=value…] | mcp | osc [port] | stats".into()),
    }
}

/// A minimal MCP server: `initialize`, `tools/list`, `tools/call`, one JSON
/// message per line. Each tool is an action; calling it runs the action.
fn mcp() -> Result<(), String> {
    let stdout = std::io::stdout();
    for line in std::io::stdin().lock().lines() {
        let Ok(request) = serde_json::from_str::<Value>(&line.map_err(|e| e.to_string())?) else { continue };
        let Some(id) = request.get("id").cloned() else { continue }; // a notification: nothing to answer
        let result = match request["method"].as_str().unwrap_or_default() {
            "initialize" => Ok(json!({
                "protocolVersion": request["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "daw-lite", "version": env!("CARGO_PKG_VERSION") },
            })),
            "ping" => Ok(json!({})),
            "tools/list" => tools().map(|tools| {
                let tools: Vec<Value> = tools.into_iter().map(|t| json!({ "name": t.name, "description": t.description, "inputSchema": t.input })).collect();
                json!({ "tools": tools })
            }),
            "tools/call" => {
                let mut action = request["params"]["arguments"].as_object().cloned().unwrap_or_default();
                action.insert("action".into(), request["params"]["name"].clone());
                let outcome = run(&Value::Object(action));
                let text = outcome.clone().err().unwrap_or_else(|| "done".into());
                Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": outcome.is_err() }))
            }
            other => Err(format!("unknown method {other}")),
        };
        let reply = match result {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(message) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": message } }),
        };
        writeln!(stdout.lock(), "{reply}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Print every OSC message that arrives on `port`.
fn osc(port: u16) -> Result<(), String> {
    let socket = std::net::UdpSocket::bind(("0.0.0.0", port)).map_err(|e| e.to_string())?;
    println!("listening for OSC on port {port}");
    let mut buf = [0; 1024];
    loop {
        let n = socket.recv(&mut buf).map_err(|e| e.to_string())?;
        if let Ok((_, rosc::OscPacket::Message(message))) = rosc::decoder::decode_udp(&buf[..n]) {
            println!("{} {:?}", message.addr, message.args);
        }
    }
}
