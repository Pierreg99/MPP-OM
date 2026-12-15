use std::{io::{Read, Write}, net::TcpListener, time::Duration};
fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("OmegaMPP: http://127.0.0.1:8080/health");
    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else { continue; };
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        let mut data = Vec::new();
        let mut b = [0; 1];
        let start = std::time::Instant::now();
        while data.len() < omegampp::MAX_HEADER && start.elapsed() < Duration::from_secs(2) {
            match stream.read(&mut b) {
                Ok(1) => { data.push(b[0]); if data.ends_with(b"\r\n\r\n") { break; } }
                _ => break,
            }
        }
        let _ = stream.write_all(omegampp::response(&data).as_bytes());
    }
    Ok(())
}
