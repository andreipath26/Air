use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
};

#[derive(Debug)]
pub(crate) struct CapturedRequest {
    pub line: String,
    pub headers: String,
    pub body: Vec<u8>,
}

/// One-shot local HTTP mock. It records the complete request and returns a JSON body.
pub(crate) fn one_shot(response_body: &'static str) -> (String, Receiver<CapturedRequest>, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock");
    let address = listener.local_addr().expect("mock address");
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("mock accept");
        let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
        let mut line = String::new();
        reader.read_line(&mut line).expect("request line");
        let mut headers = String::new();
        let mut content_length = 0usize;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).expect("request header");
            if header == "\r\n" || header.is_empty() { break; }
            if let Some(value) = header.strip_prefix("Content-Length:").or_else(|| header.strip_prefix("content-length:")) {
                content_length = value.trim().parse().unwrap_or(0);
            }
            headers.push_str(&header);
        }
        let mut body = vec![0; content_length];
        reader.read_exact(&mut body).expect("request body");
        tx.send(CapturedRequest { line, headers, body }).expect("send request");
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response_body.len(), response_body
        );
        stream.write_all(response.as_bytes()).expect("mock response");
        stream.flush().expect("flush mock response");
    });
    (format!("http://{address}"), rx, handle)
}
