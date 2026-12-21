//! One local session per process. Serialize edits and renders so a rejected
//! upload never touches the active design.
mod cart;
mod spotify;

use crate::Format;
use base64::{Engine, engine::general_purpose::STANDARD};
use cart::Cart;
use spotibuy::{Color, Design, MAX_BYTES, Product};
use std::io::{Cursor, Read};
use tiny_http::{Header, Method, Request, Response, Server};

type Reply = Response<Cursor<Vec<u8>>>;

pub fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let host = server.server_addr().to_string();
    println!("http://{host}");
    let mut design = Design::demo();
    let mut cart = Cart::default();
    for mut request in server.incoming_requests() {
        let reply = route(&mut request, &host, &mut design, &mut cart);
        // The browser may cancel an in-flight preview.
        let _ = request.respond(reply);
    }
    Ok(())
}

fn reply(status: u16, mime: &str, body: impl Into<Vec<u8>>) -> Reply {
    let mut response = Response::from_data(body.into()).with_status_code(status);
    for (key, value) in [
        ("Content-Type", mime),
        ("Cache-Control", "no-store"),
        ("X-Content-Type-Options", "nosniff"),
        ("Cross-Origin-Resource-Policy", "same-origin"),
        (
            "Content-Security-Policy",
            "default-src 'self'; connect-src 'self' blob:; img-src 'self' blob: data:; frame-ancestors 'none'; base-uri 'none'; form-action 'none'",
        ),
    ] {
        response.add_header(Header::from_bytes(key, value).unwrap());
    }
    response
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    request
        .headers()
        .iter()
        .find(|h| h.field.equiv(name))
        .map(|h| h.value.as_str())
}

fn route(request: &mut Request, host: &str, design: &mut Design, cart: &mut Cart) -> Reply {
    const TEXT: &str = "text/plain; charset=utf-8";
    // Reject DNS rebinding and cross-origin edits, including ordinary HTML forms.
    if header(request, "Host") != Some(host)
        || (request.method() == &Method::Post
            && header(request, "Origin") != Some(&format!("http://{host}")))
    {
        return reply(403, TEXT, "Local requests only");
    }
    match (request.method(), request.url()) {
        (&Method::Get, "/") => reply(200, "text/html; charset=utf-8", include_str!("index.html")),
        (&Method::Get, "/shop.js") => reply(
            200,
            "text/javascript; charset=utf-8",
            include_str!("shop.js"),
        ),
        (&Method::Get, "/style.css") => reply(200, "text/css", include_str!("style.css")),
        (&Method::Get, "/collection") => reply(200, TEXT, design.title()),
        (&Method::Get, "/spotify-logo.svg") => {
            reply(200, "image/svg+xml", include_str!("spotify-logo.svg"))
        }
        (&Method::Post, "/spotify") => match spotify::lookup(request.as_reader()) {
            Ok(album) => reply(200, "application/json", album),
            Err((status, message)) => reply(status, TEXT, message),
        },
        (&Method::Post, "/design") => match upload(request) {
            Ok(next) => {
                *design = next;
                reply(204, TEXT, "")
            }
            Err(message) => reply(400, TEXT, message),
        },
        (&Method::Get, "/cart") => reply(200, "application/json", cart.json()),
        (&Method::Post, path) if let Some(item) = path.strip_prefix("/cart/") => {
            let Some((product, color, format)) = variant(item) else {
                return reply(404, TEXT, "Unknown product, color or format");
            };
            match cart.add(design, product, color, format) {
                Ok(()) => reply(200, "application/json", cart.json()),
                Err(message) => reply(409, TEXT, message),
            }
        }
        (&Method::Post, path) if let Some(item) = path.strip_prefix("/remove/") => {
            let id = item.parse().ok();
            if id.is_some_and(|id| cart.remove(id)) {
                reply(200, "application/json", cart.json())
            } else {
                reply(404, TEXT, "Unknown cart item")
            }
        }
        (&Method::Post, path) if path == "/download" || path.starts_with("/download/") => {
            let format = match path.strip_prefix("/download/") {
                None => None,
                Some(extension) => match Format::parse(extension) {
                    Some(format) => Some(format),
                    None => return reply(404, TEXT, "Unknown download format"),
                },
            };
            if cart.is_empty() {
                return reply(409, TEXT, "Your cart is empty.");
            }
            match cart.archive(format) {
                Ok(bytes) => reply(200, "application/zip", bytes).with_header(
                    Header::from_bytes("Content-Disposition", "attachment; filename=spotibuy.zip")
                        .unwrap(),
                ),
                Err(err) if err.kind() == std::io::ErrorKind::FileTooLarge => reply(
                    409,
                    TEXT,
                    "The images exceed 128 MiB. Remove items or try another format.",
                ),
                Err(_) => reply(500, TEXT, "Could not prepare the archive."),
            }
        }
        (&Method::Get, path) => match path.strip_prefix('/').and_then(variant) {
            Some((product, color, format)) => {
                reply(200, format.mime(), format.render(design, product, color))
            }
            None => reply(404, TEXT, "Unknown product, color or format"),
        },
        _ => reply(404, TEXT, "Unknown route"),
    }
}

fn variant(path: &str) -> Option<(Product, Color, Format)> {
    // Existing extensionless links still return the original vector artwork.
    let (path, format) = match path.split_once('.') {
        Some((path, extension)) => (path, Format::parse(extension)?),
        None => (path, Format::Svg),
    };
    let (product, color) = path.split_once('/')?;
    let product = crate::parse_product(product)?;
    let color = match color {
        "ink" => Color::Ink,
        "forest" => Color::Forest,
        "wine" => Color::Wine,
        _ => return None,
    };
    Some((product, color, format))
}

fn name(request: &Request, key: &'static str) -> Result<String, String> {
    header(request, key)
        .filter(|value| value.len() <= 512)
        .and_then(|value| STANDARD.decode(value).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|text| text.encode_utf16().count() <= 128)
        .ok_or_else(|| "Use up to 128 characters each for artist and album.".into())
}

fn upload(request: &mut Request) -> Result<Design, String> {
    let artist = name(request, "X-Artist")?;
    let album = name(request, "X-Album")?;
    let mut bytes = Vec::new();
    request
        .as_reader()
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Could not read cover")?;
    Design::from_cover(&bytes, &artist, &album)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_require_a_known_color_and_an_exact_extension() {
        let original = Some((Product::Vinyl, Color::Forest, Format::Svg));
        assert_eq!(variant("vinyl/forest"), original);
        assert_eq!(variant("vinyl/forest.svg"), original);
        assert_eq!(
            variant("vinyl/forest.png"),
            Some((Product::Vinyl, Color::Forest, Format::Png))
        );
        for invalid in [
            "vinyl/ink.",
            "vinyl/ink.jpg",
            "vinyl/ink.svg.png",
            "vinyl/ink.svg/",
            "vinyl/blue.png",
        ] {
            assert_eq!(variant(invalid), None);
        }
    }
}
