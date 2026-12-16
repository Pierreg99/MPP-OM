//! Strict health-only HTTP header validation. No request bodies supported.
pub fn valid_header(request: &str) -> bool {
    let Some(head) = request.strip_suffix("\r\n\r\n") else { return false; };
    let mut lines = head.split("\r\n");
    let Some(line) = lines.next() else { return false; };
    let fields: Vec<_> = line.split(' ').collect();
    if fields.len() != 3 || fields.iter().any(|s| s.is_empty()) || !matches!(fields[2], "HTTP/1.0" | "HTTP/1.1") { return false; }
    if !fields[1].starts_with('/') || fields[1].bytes().any(|b| !(0x21..=0x7e).contains(&b)) { return false; }
    let mut host = false;
    let mut length = false;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else { return false; };
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') { return false; }
        if value.bytes().any(|b| b < 0x20 && b != b'\t' || b == 0x7f) { return false; }
        if name.eq_ignore_ascii_case("transfer-encoding") { return false; }
        if name.eq_ignore_ascii_case("content-length") {
            if length || value.trim() != "0" { return false; }
            length = true;
        }
        if name.eq_ignore_ascii_case("host") {
            if host || value.trim().is_empty() || value.trim().bytes().any(|b| b.is_ascii_whitespace()) { return false; }
            host = true;
        }
    }
    fields[2] == "HTTP/1.0" || host
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn good() { assert!(valid_header("GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")); }
    #[test] fn reject() {
        for s in ["GET / HTTP/1.1\r\n\r\n", "GET / HTTP/1.1\r\nHost: a\r\nHost: b\r\n\r\n", "GET / HTTP/1.0\r\nTransfer-Encoding: chunked\r\n\r\n", "GET / HTTP/1.0\r\nContent-Length: 1\r\n\r\n"] { assert!(!valid_header(s)); }
    }
}
