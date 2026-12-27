//! Incremental HTTP callback collector. Callers enforce response size limits.
#[derive(Default, Debug)]
pub struct Sink {
    pub body: Vec<u8>,
    pub headers: Vec<(String, String)>,
    /// Last parseable status, initially zero.
    pub status: u16,
    header_line: Vec<u8>,
}
impl Sink {
    /// Feed header bytes only. Complete lines from all response blocks are
    /// retained in arrival order, including repeated field names.
    pub fn feed(&mut self, bytes: &[u8]) {
        self.header_line.extend_from_slice(bytes);
        while let Some(position) = self.header_line.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.header_line.drain(..=position).collect();
            let text = String::from_utf8_lossy(&line);
            let text = text.trim_end();
            if let Some(rest) = text.strip_prefix("HTTP/") {
                // "HTTP/1.1 200 OK"
                if let Some(code) = rest.split_whitespace().nth(1) {
                    if let Ok(status) = code.parse::<u16>() {
                        self.status = status;
                    }
                }
            } else if let Some((name, value)) = text.split_once(':') {
                self.headers
                    .push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
            }
        }
    }
}
