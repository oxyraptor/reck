use model::{CaptureResponse, CaputreRequest};
mod model;
use clap::Parser;

#[derive(Parser, Debug)]
struct Cli {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    #[arg(long, default_value_t = 9000)]
    port: u16,

    #[arg(long, default_value = "http://127.0.0.1:8080")]
    forward: Option<String>,
}

fn main() {
    let req = CaputreRequest {
        method: String::from("POST"),
        uri: String::from("/api/data"),
        header: Vec::new(),
        body: b"Hello, Rust!".to_vec(),
    };

    let cli = Cli::parse();
    println!("{:#?}", cli);

    println!("Request Body {}", req.body_as_text());
}
