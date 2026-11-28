//! Operator-managed loopback OpenAI-compatible server (OpenSet candidate).
//! Does not launch, download, identify model bytes or enforce server memory limits.
use crate::{Completion, CompletionBackend, GenerationOptions, ModelFamily, ResourceLimits, StablePromptBuilder, ThinkingMode};
use serde_json::{json, Value};
use std::{io::Read, time::{Duration, Instant}};

const MAX_RESPONSE: usize = 128 * 1024;
const MAX_OUTPUT: usize = 32 * 1024;

pub struct OpenSetBackend {
    base: String,
    model: String,
    agent: ureq::Agent,
    limits: ResourceLimits,
}
impl OpenSetBackend {
    /// Restrict the destination to numeric IPv4 loopback and an explicit port.
    /// The server is operator-managed, so limits here govern requests only.
    pub fn new(port: u16, model: &str, limits: ResourceLimits) -> Result<Self, String> {
        if port == 0 || model.trim().is_empty() || model.len() > 256 || model.chars().any(char::is_control) {
            return Err("invalid local port or model identifier".into());
        }
        let limits = limits.effective_for(ModelFamily::Qwen25Coder7B)?;
        Ok(Self { base: format!("http://127.0.0.1:{port}"), model: model.into(),
            agent: ureq::AgentBuilder::new().redirects(0).try_proxy_from_env(false)
                .timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(120)).build(), limits })
    }
    fn decode(response: ureq::Response) -> Result<Value, String> {
        if response.status() != 200 { return Err("unexpected local server status".into()); }
        let mut bytes = Vec::new();
        response.into_reader().take((MAX_RESPONSE + 1) as u64).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
        if bytes.len() > MAX_RESPONSE { return Err("local response exceeds byte cap".into()); }
        serde_json::from_slice(&bytes).map_err(|e|e.to_string())
    }
    /// Exact advertised ID check, not a cryptographic model identity check.
    pub fn check_model(&self) -> Result<(), String> {
        let response = self.agent.get(&format!("{}/v1/models", self.base)).call().map_err(|e|e.to_string())?;
        let value = Self::decode(response)?;
        let models = value.get("data").and_then(Value::as_array).ok_or("invalid model inventory")?;
        if !models.iter().any(|v|v.get("id").and_then(Value::as_str)==Some(self.model.as_str())) {
            return Err("requested model ID is not advertised by local server".into());
        }
        Ok(())
    }
}
// Normalize exactly one complete Markdown source wrapper for a known source
// grammar. Never extract arbitrary snippets from prose or multiple blocks.
fn normalize_source(content: &str, grammar: Option<crate::OutputGrammar>) -> Result<String, String> {
    let content = content.trim();
    if content.is_empty() { return Err("local model returned empty source".into()); }
    if content.len() > MAX_OUTPUT { return Err("local model source exceeds byte cap".into()); }
    let source = if content.starts_with("```") {
        let (header, rest) = content.split_once('\n').ok_or("incomplete source fence")?;
        let label = header.trim_end_matches('\r').strip_prefix("```").ok_or("invalid source fence")?;
        let allowed = match grammar {
            Some(crate::OutputGrammar::Rust) => matches!(label, "" | "rust" | "rs"),
            Some(crate::OutputGrammar::Python) => matches!(label, "" | "python" | "py"),
            _ => false,
        };
        if !allowed { return Err("source fence language does not match requested grammar".into()); }
        let (body, closing) = rest.rsplit_once('\n').ok_or("missing closing source fence")?;
        if closing.trim_end_matches('\r') != "```" || body.contains("```") {
            return Err("multiple, nested or incomplete source fences".into());
        }
        body.trim()
    } else {
        if content.contains("```") { return Err("source contains prose or embedded fences".into()); }
        content
    };
    if source.is_empty() { return Err("local model returned empty source".into()); }
    match grammar { Some(g) => g.filter_output(source), None => Ok(source.to_owned()) }
}

impl CompletionBackend for OpenSetBackend {
    fn complete(&self, prompt: &str, options: &GenerationOptions) -> Result<Completion, String> {
        if options.thinking != ThinkingMode::Direct { return Err("OpenSet reasoning budget is not supported".into()); }
        let prompt = StablePromptBuilder::default().build(prompt)?;
        let cap = options.max_new_tokens.min(self.limits.max_new_tokens);
        if cap == 0 || cap >= self.limits.context_tokens { return Err("invalid output budget".into()); }
        // Conservative byte bound reserves space for the chat template. The
        // external server must enforce its configured token context as well.
        let budget = (self.limits.context_tokens - cap).saturating_sub(128) as usize;
        if prompt.system_prefix().len() + prompt.user_prompt().len() > budget {
            return Err("prompt exceeds conservative local context budget".into());
        }
        self.check_model()?;
        let started = Instant::now();
        let body = json!({"model":self.model,"messages":[{"role":"system","content":prompt.system_prefix()},
            {"role":"user","content":prompt.user_prompt()}],"temperature":0.2,"top_p":0.95,"max_tokens":cap,"stream":false});
        let response = self.agent.post(&format!("{}/v1/chat/completions",self.base)).send_json(body).map_err(|e|e.to_string())?;
        let value = Self::decode(response)?;
        if value.get("model").and_then(Value::as_str) != Some(self.model.as_str()) { return Err("completion model ID mismatch".into()); }
        if value.pointer("/choices/0/finish_reason").and_then(Value::as_str)!=Some("stop") { return Err("completion did not finish normally".into()); }
        let message = value.pointer("/choices/0/message").ok_or("missing completion message")?;
        if message.get("tool_calls").is_some_and(|v| !v.is_null() && v.as_array().is_none_or(|a| !a.is_empty())) {
            return Err("tool calls are not supported".into());
        }
        let content = message.get("content").and_then(Value::as_str).ok_or("missing completion content")?.trim();
        let text = normalize_source(content, options.grammar)?;
        Ok(Completion {text,elapsed:started.elapsed()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{BufRead,BufReader,Write}, net::TcpListener, thread};
    fn fixture(responses: Vec<Value>) -> (u16, thread::JoinHandle<Vec<String>>) {
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let port=listener.local_addr().unwrap().port();
        let worker=thread::spawn(move || {
            let mut requests=Vec::new();
            for value in responses {
                let (mut socket,_)=listener.accept().unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut reader=BufReader::new(&mut socket);
                let mut headers=String::new();
                loop { let mut line=String::new(); reader.read_line(&mut line).unwrap(); if line=="\r\n" || line.is_empty(){break;} headers.push_str(&line); }
                let len=headers.lines().find_map(|line|line.split_once(':').filter(|(k,_)|k.eq_ignore_ascii_case("content-length")).map(|(_,v)|v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                let mut body=vec![0;len]; reader.read_exact(&mut body).unwrap();
                requests.push(format!("{headers}{}",String::from_utf8(body).unwrap()));
                drop(reader);
                let body=value.to_string();
                write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
            }
            requests
        });
        (port,worker)
    }
    fn inventory()->Value{json!({"data":[{"id":"qwen-local"}]})}
    fn response(reason:&str)->Value{json!({"model":"qwen-local","choices":[{"finish_reason":reason,"message":{"content":"fn answer()->u32{42}"}}]})}
    #[test] fn local_protocol_and_bounds() {
        let (port,worker)=fixture(vec![inventory(),response("stop")]);
        let backend=OpenSetBackend::new(port,"qwen-local",ResourceLimits::default()).unwrap();
        let options=GenerationOptions{grammar:Some(crate::OutputGrammar::Rust),..Default::default()};
        assert_eq!(backend.complete("return 42",&options).unwrap().text,"fn answer()->u32{42}");
        let requests=worker.join().unwrap();
        assert!(requests[0].starts_with("GET /v1/models "));
        assert!(requests[1].starts_with("POST /v1/chat/completions "));
        assert!(requests[1].contains("\"max_tokens\":256"));
    }
    #[test] fn accepts_single_matching_source_wrapper_from_server() {
        let mut reply = response("stop");
        reply["choices"][0]["message"]["content"] = json!("```rust\nfn answer()->u32{42}\n```");
        let (port,worker)=fixture(vec![inventory(),reply]);
        let backend=OpenSetBackend::new(port,"qwen-local",ResourceLimits::default()).unwrap();
        let options=GenerationOptions{grammar:Some(crate::OutputGrammar::Rust),..Default::default()};
        assert_eq!(backend.complete("return 42",&options).unwrap().text,"fn answer()->u32{42}");
        worker.join().unwrap();
    }
    #[test] fn source_wrapper_rejects_wrong_language_prose_and_multiple_blocks() {
        let rust = Some(crate::OutputGrammar::Rust);
        for input in ["", "```rust\n\n```", "```python\nfn answer(){}\n```",
            "Here is code:\n```rust\nfn answer(){}\n```", "```rust\nfn answer(){}",
            "```rust\nfn a(){}\n```\n```rust\nfn b(){}\n```",
            "```rust\nfn answer(){}\n```\nExplanation", "```rust\nnot source\n```"] {
            assert!(normalize_source(input,rust).is_err(), "accepted {input:?}");
        }
        assert!(normalize_source(&"x".repeat(MAX_OUTPUT+1),rust).is_err());
        assert!(normalize_source("```rust\nfn a(){}\n```",None).is_err());
        assert_eq!(normalize_source("```rs\r\nfn a(){}\r\n```",rust).unwrap(),"fn a(){}");
        assert_eq!(normalize_source("```python\ndef answer():\n    return 42\n```",Some(crate::OutputGrammar::Python)).unwrap(),"def answer():\n    return 42");
    }
    #[test] fn rejects_truncation_and_wrong_model() {
        let (port,worker)=fixture(vec![inventory(),response("length")]);
        let backend=OpenSetBackend::new(port,"qwen-local",ResourceLimits::default()).unwrap();
        assert!(backend.complete("task",&Default::default()).is_err()); worker.join().unwrap();
        let (port,worker)=fixture(vec![inventory()]);
        let backend=OpenSetBackend::new(port,"wrong",ResourceLimits::default()).unwrap();
        assert!(backend.check_model().is_err()); worker.join().unwrap();
    }
    #[test] fn invalid_port_and_overbudget_prompt_fail_before_network() {
        assert!(OpenSetBackend::new(0,"qwen-local",ResourceLimits::default()).is_err());
        let backend=OpenSetBackend::new(1,"qwen-local",ResourceLimits::default()).unwrap();
        assert!(backend.complete(&"x".repeat(3000),&Default::default()).unwrap_err().contains("context budget"));
    }
}
