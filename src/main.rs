use std::net::TcpListener;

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

async fn process_socket<T>(socket: T) {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let addr = format!("{}:{}", cli.host, cli.port);

    let listener = TcpListener::bind("127.0.0.1:8080")?;

    println!("Listening on {}", addr);
    Ok(())
}
