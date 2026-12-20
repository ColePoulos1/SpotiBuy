use spotibuy::{Product, render_demo};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let product = match (args.next().as_deref().and_then(|s| s.to_str()), args.next()) {
        (Some("tee"), None) => Product::Tee,
        (Some("poster"), None) => Product::Poster,
        _ => {
            eprintln!("Usage: spotibuy <tee|poster>");
            return ExitCode::from(2);
        }
    };
    println!("{}", render_demo(product));
    ExitCode::SUCCESS
}
