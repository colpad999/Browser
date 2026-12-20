mod blocker;
mod cef;
mod browser;
mod platform;
mod privacy;

use std::{env, path::PathBuf, process};
use blocker::{AdBlockEngine, Decision};

fn main() {
    if let Err(error) = run() {
        eprintln!("Rust Browser: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "status".to_string());
    match command.as_str() {
        "check" => {
            let url = args.next().ok_or("usage: rust-browser check <request-url> [page-url]")?;
            let page = args.next().unwrap_or_else(|| url.clone());
            let engine = AdBlockEngine::from_file(&PathBuf::from("filters/default.txt"))?;
            match engine.check(&url, &page, "script")? {
                Decision::Block => println!("BLOCK  {url}"),
                Decision::Allow => println!("ALLOW  {url}"),
            }
        }
        "status" => {
            println!("Rust Browser v{}", env!("CARGO_PKG_VERSION"));
            println!("Platform: Linux");
            println!("Engine: Chromium via CEF (integration scaffold)");
            println!("Adblock: Rust adblock engine");
            println!("\nCommands:\n  rust-browser check <request-url> [page-url]\n  rust-browser status");
        }
        other => return Err(format!("unknown command: {other}").into()),
    }
    Ok(())
}
