mod shop;
use spotibuy::{Color, Design, MAX_BYTES, Product};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Svg,
    Png,
}

impl Format {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "svg" => Some(Self::Svg),
            "png" => Some(Self::Png),
            _ => None,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
        }
    }

    fn mime(self) -> &'static str {
        match self {
            Self::Svg => "image/svg+xml",
            Self::Png => "image/png",
        }
    }

    fn render(self, design: &Design, product: Product, color: Color) -> Vec<u8> {
        match self {
            Self::Svg => design.render_in(product, color).into_bytes(),
            Self::Png => design.render_png(product, color),
        }
    }
}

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

fn arguments() -> Option<(Product, Format, Option<Custom>)> {
    let mut args = std::env::args_os().skip(1);
    let product = parse_product(args.next()?.to_str()?)?;
    let mut format = None;

    let (mut cover, mut artist, mut album) = (None, None, None);
    while let Some(flag) = args.next() {
        let value = args.next()?;
        if value.is_empty() || value.to_str().is_some_and(|s| s.starts_with("--")) {
            return None;
        }
        match flag.to_str()? {
            "--format" if format.is_none() => format = Some(Format::parse(value.to_str()?)?),
            "--cover" if cover.is_none() => cover = Some(PathBuf::from(value)),
            "--artist" if artist.is_none() => artist = Some(value.into_string().ok()?),
            "--album" if album.is_none() => album = Some(value.into_string().ok()?),
            _ => return None,
        }
    }
    let custom = match (cover, artist, album) {
        (None, None, None) => None,
        (Some(cover), Some(artist), Some(album)) => Some(Custom {
            cover,
            artist,
            album,
        }),
        _ => return None,
    };
    Some((product, format.unwrap_or(Format::Svg), custom))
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
    let Some((product, format, custom)) = arguments() else {
        eprintln!(
            "Usage: spotibuy shop\n       spotibuy <tee|poster|vinyl|cassette> [--format svg|png] [--cover PATH --artist NAME --album TITLE]"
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
    let mut output = format.render(&design, product, Color::default());
    // Preserve the CLI's trailing newline only for text output.
    if format == Format::Svg {
        output.push(b'\n');
    }
    if let Err(err) = io::stdout().lock().write_all(&output) {
        eprintln!("spotibuy: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
