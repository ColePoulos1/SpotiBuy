//! One local session per process. Serialize edits and renders so a rejected
//! upload never touches the active design.
use base64::{Engine, engine::general_purpose::STANDARD};
use spotibuy::{Color, Design, MAX_BYTES, Product};
use std::io::{Cursor, Read};
use tiny_http::{Header, Method, Request, Response, Server};

type Reply = Response<Cursor<Vec<u8>>>;

pub fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let host = server.server_addr().to_string();
    println!("http://{host}");
    let mut design = Design::demo();
    for mut request in server.incoming_requests() {
        let reply = route(&mut request, &host, &mut design);
        // The browser may cancel an in-flight preview.
        let _ = request.respond(reply);
    }
    Ok(())
}

fn reply(status: u16, mime: &str, body: impl Into<String>) -> Reply {
    let mut response = Response::from_data(body.into().into_bytes()).with_status_code(status);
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

fn route(request: &mut Request, host: &str, design: &mut Design) -> Reply {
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
        (&Method::Post, "/design") => match upload(request) {
            Ok(next) => {
                *design = next;
                reply(204, TEXT, "")
            }
            Err(message) => reply(400, TEXT, message),
        },
        (&Method::Get, path) => match variant(path) {
            Some((product, color)) => reply(200, "image/svg+xml", design.render_in(product, color)),
            None => reply(404, TEXT, "Unknown product or color"),
        },
        _ => reply(404, TEXT, "Unknown route"),
    }
}

fn variant(path: &str) -> Option<(Product, Color)> {
    let (product, color) = path.strip_prefix('/')?.split_once('/')?;
    let product = match product {
        "tee" => Product::Tee,
        "poster" => Product::Poster,
        _ => return None,
    };
    let color = match color {
        "ink" => Color::Ink,
        "forest" => Color::Forest,
        "wine" => Color::Wine,
        _ => return None,
    };
    Some((product, color))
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
