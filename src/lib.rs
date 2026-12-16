pub const MAX_HEADER: usize = 8192;

pub fn response(request: &[u8]) -> &'static str {
    const BAD: &str = "HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    if request.len() > MAX_HEADER || !request.ends_with(b"\r\n\r\n") { return BAD; }
    let Ok(s) = std::str::from_utf8(request) else { return BAD; };
    if !http::valid_header(s) { return BAD; }
    let Some(line) = s.split("\r\n").next() else { return BAD; };
    match line {
        "GET /health HTTP/1.1" | "GET /health HTTP/1.0" =>
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\nConnection: close\r\n\r\n{\"status\":\"ok\"}",
        _ => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn health() {
        let r = response(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n");
        assert!(r.starts_with("HTTP/1.1 200"));
        assert_eq!(r.split("\r\n\r\n").nth(1).unwrap().len(), 15);
    }
    #[test] fn unknown() { assert!(response(b"GET /no HTTP/1.1\r\nHost: localhost\r\n\r\n").contains("404")); }
    #[test] fn bounds() {
        assert!(response(&vec![0; MAX_HEADER + 1]).contains("400"));
        assert!(response(b"GET /health").contains("400"));
    }
}

pub mod wire;
pub mod http;

pub mod abi;
pub mod supervisor;
