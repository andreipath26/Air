//! Native newline-delimited JSON-RPC 2.0 client for the official GitHub MCP
//! server launched as `gh github-mcp-server stdio`. No Node or Docker runtime
//! is involved; authentication is inherited from the GitHub CLI environment.

use crate::error::{ApiError, Result};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, BufWriter, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

const PROTOCOL_VERSION: &str = "2024-11-05";
const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

pub struct McpStdioClient {
    child: Child,
    reader: BufReader<ChildStdout>,
    writer: BufWriter<ChildStdin>,
    next_id: u64,
}

impl McpStdioClient {
    /// Spawn `gh github-mcp-server stdio`, perform MCP initialize, and send the
    /// initialized notification. The process is started directly, without a shell.
    pub fn spawn() -> Result<Self> {
        let mut child = Command::new("gh")
            .args(["github-mcp-server", "stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|error| {
                ApiError::Stdio(format!(
                    "could not start gh github-mcp-server stdio: {error}"
                ))
            })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| ApiError::Stdio("gh stdin pipe unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| ApiError::Stdio("gh stdout pipe unavailable".into()))?;
        let mut client = Self {
            child,
            reader: BufReader::new(stdout),
            writer: BufWriter::new(stdin),
            next_id: 1,
        };
        client.request(
            "initialize",
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {},
                "clientInfo": {"name":"air-github","version":env!("CARGO_PKG_VERSION")}
            }),
        )?;
        client.notify("notifications/initialized", json!({}))?;
        Ok(client)
    }

    pub fn list_tools(&mut self) -> Result<Value> {
        self.request("tools/list", json!({}))
    }

    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value> {
        self.request("tools/call", json!({"name":name,"arguments":arguments}))
    }

    pub fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| ApiError::Stdio("JSON-RPC request id exhausted".into()))?;
        write_request(&mut self.writer, id, method, params)
            .map_err(|error| ApiError::Stdio(error.to_string()))?;
        next_response(&mut self.reader, &json!(id))
    }

    pub fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        let value = json!({"jsonrpc":"2.0","method":method,"params":params});
        serde_json::to_writer(&mut self.writer, &value)?;
        self.writer
            .write_all(b"\n")
            .map_err(|error| ApiError::Stdio(error.to_string()))?;
        self.writer
            .flush()
            .map_err(|error| ApiError::Stdio(error.to_string()))
    }
}

impl Drop for McpStdioClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn write_request<W: Write>(
    writer: &mut W,
    id: u64,
    method: &str,
    params: Value,
) -> std::io::Result<()> {
    let request = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
    serde_json::to_writer(&mut *writer, &request)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

/// Read line-framed JSON-RPC until the requested response arrives, ignoring
/// server notifications and messages for other request identifiers.
fn next_response<R: BufRead>(reader: &mut R, expected_id: &Value) -> Result<Value> {
    loop {
        let mut line = String::new();
        let count = reader
            .read_line(&mut line)
            .map_err(|error| ApiError::Stdio(error.to_string()))?;
        if count == 0 {
            return Err(ApiError::Stdio(
                "MCP server closed stdout before replying".into(),
            ));
        }
        if line.len() > MAX_FRAME_BYTES {
            return Err(ApiError::Stdio(
                "MCP JSON-RPC frame exceeds 8 MiB limit".into(),
            ));
        }
        if line.trim().is_empty() {
            continue;
        }
        let frame: Value = serde_json::from_str(&line)?;
        if frame.get("id") != Some(expected_id) {
            continue;
        }
        if let Some(error) = frame.get("error") {
            return Err(ApiError::JsonRpc(error.to_string()));
        }
        return frame
            .get("result")
            .cloned()
            .ok_or_else(|| ApiError::JsonRpc("response has neither result nor error".into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn request_is_one_json_rpc_message_per_newline() {
        let mut output = Vec::new();
        write_request(&mut output, 9, "tools/list", json!({})).unwrap();
        assert_eq!(output.iter().filter(|byte| **byte == b'\n').count(), 1);
        let frame: Value = serde_json::from_slice(&output[..output.len() - 1]).unwrap();
        assert_eq!(frame["jsonrpc"], "2.0");
        assert_eq!(frame["id"], 9);
        assert_eq!(frame["method"], "tools/list");
    }

    #[test]
    fn response_reader_skips_notifications_and_matches_id() {
        let frames = concat!(
            "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/progress\",\"params\":{}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":6,\"result\":{\"ignored\":true}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{\"tools\":[]}}\n"
        );
        let mut reader = BufReader::new(Cursor::new(frames.as_bytes()));
        let result = next_response(&mut reader, &json!(7)).unwrap();
        assert_eq!(result, json!({"tools":[]}));
    }

    #[test]
    fn response_reader_surfaces_json_rpc_errors() {
        let frames = "{\"jsonrpc\":\"2.0\",\"id\":3,\"error\":{\"code\":-32601,\"message\":\"method not found\"}}\n";
        let mut reader = BufReader::new(Cursor::new(frames.as_bytes()));
        assert!(matches!(
            next_response(&mut reader, &json!(3)),
            Err(ApiError::JsonRpc(_))
        ));
    }
}
