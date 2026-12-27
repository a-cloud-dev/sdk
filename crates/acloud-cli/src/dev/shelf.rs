use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, PoisonError, RwLock};
use std::time::Duration;

use crate::Result;
use crate::messages::dev as messages;

const PATIENCE: Duration = Duration::from_secs(10);

type Files = Arc<RwLock<HashMap<String, Vec<u8>>>>;

pub struct Shelf {
    files: Files,
    pub port: u16,
}

fn requested(stream: &TcpStream) -> std::io::Result<String> {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first)?;
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let target = first.split_whitespace().nth(1).unwrap_or_default();
    Ok(target.trim_start_matches('/').to_owned())
}

fn answer(mut stream: TcpStream, files: &Files) -> std::io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let path = requested(&stream)?;
    let found = files
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&path)
        .cloned();
    let (status, body) = match found {
        Some(body) => ("200 OK", body),
        None => ("404 Not Found", Vec::new()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(&body)
}

impl Shelf {
    /// Opens on `kept`, the port an earlier run told the server, or on a free one.
    pub fn open(bind: &str, kept: Option<u16>) -> Result<Self> {
        let listener = TcpListener::bind((bind, kept.unwrap_or(0))).map_err(|problem| {
            kept.map_or_else(
                || messages::cannot_listen(&problem),
                |port| messages::source_port_taken(port, &problem),
            )
        })?;
        let port = listener
            .local_addr()
            .map_err(|e| messages::cannot_listen(&e))?
            .port();
        let files = Files::default();
        let shared = Arc::clone(&files);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let files = Arc::clone(&shared);
                std::thread::spawn(move || answer(stream, &files));
            }
        });
        Ok(Self { files, port })
    }

    pub fn replace(&self, files: HashMap<String, Vec<u8>>) {
        *self.files.write().unwrap_or_else(PoisonError::into_inner) = files;
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;

    use super::Shelf;

    #[test]
    fn a_taken_port_is_named_and_no_other_one_is_used() -> std::io::Result<()> {
        let other = TcpListener::bind("127.0.0.1:0")?;
        let port = other.local_addr()?.port();

        let refused = Shelf::open("127.0.0.1", Some(port)).map(|shelf| shelf.port);

        let said = refused.map_err(|failure| failure.to_string());
        assert!(
            said.is_err_and(
                |said| said.contains(&format!("Stop the program that uses port {port}"))
            )
        );
        Ok(())
    }
}
