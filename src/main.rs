mod shop;
use spotibuy::{Design, MAX_BYTES, Product};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

struct Custom {
    cover: PathBuf,
    artist: String,
    album: String,
}

fn parse_product(name: &str) -> Option<Product> {
    match name {
        "tee" => Some(Product::Tee),
        "poster" => Some(Product::Poster),
        "vinyl" => Some(Product::Vinyl),
        "cassette" => Some(Product::Cassette),
        _ => None,
    }
}

fn arguments() -> Option<(Product, Option<Custom>)> {
    let mut args = std::env::args_os().skip(1).peekable();
    let product = parse_product(args.next()?.to_str()?)?;
    if args.peek().is_none() {
        return Some((product, None));
    }

    let (mut cover, mut artist, mut album) = (None, None, None);
    while let Some(flag) = args.next() {
        let value = args.next()?;
        if value.is_empty() || value.to_str().is_some_and(|s| s.starts_with("--")) {
            return None;
        }
        match flag.to_str()? {
            "--cover" if cover.is_none() => cover = Some(PathBuf::from(value)),
            "--artist" if artist.is_none() => artist = Some(value.into_string().ok()?),
            "--album" if album.is_none() => album = Some(value.into_string().ok()?),
            _ => return None,
        }
    }
    Some((
        product,
        Some(Custom {
            cover: cover?,
            artist: artist?,
            album: album?,
        }),
    ))
}

fn read_cover(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn main() -> ExitCode {
    if std::env::args_os().skip(1).eq(["shop"]) {
        return match shop::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("spotibuy: {err}");
                ExitCode::FAILURE
            }
        };
    }
    let Some((product, custom)) = arguments() else {
        eprintln!(
            "Usage: spotibuy shop\n       spotibuy <tee|poster|vinyl|cassette> [--cover PATH --artist NAME --album TITLE]"
        );
        return ExitCode::from(2);
    };
    let design = match custom {
        None => Design::demo(),
        Some(input) => {
            let result = read_cover(&input.cover)
                .map_err(|err| err.to_string())
                .and_then(|bytes| Design::from_cover(&bytes, &input.artist, &input.album));
            match result {
                Ok(design) => design,
                Err(err) => {
                    eprintln!("spotibuy: {}: {err}", input.cover.display());
                    return ExitCode::FAILURE;
                }
            }
        }
    };
    println!("{}", design.render(product));
    ExitCode::SUCCESS
}
