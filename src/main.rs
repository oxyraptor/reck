use model::{CaptureResponse, CaputreRequest};
mod model;
struct Cli {
    host: String,
    port: u16,
    forward: Option<String>,
}

fn main() {
    let req = CaputreRequest {
        method: String::from("POST"),
        uri: String::from("/api/data"),
        header: Vec::new(),
        body: b"Hello, Rust!".to_vec(),
    };

    println!("Request Body {}", req.body_as_text());
}
