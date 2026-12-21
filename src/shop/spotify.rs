//! Fetch album details and cover bytes for the upload form. This module has no access to designs or the cart.
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use spotibuy::MAX_BYTES;
use std::{env, io::Read, time::Duration};
use ureq::{
    Agent, Body,
    http::{Request, Response},
};

type Error = (u16, &'static str);
const INVALID: Error = (
    400,
    "Use a link like https://open.spotify.com/album/ followed by a 22-character album ID.",
);
const UNAVAILABLE: Error = (
    502,
    "Spotify lookup is unavailable. Try again later or continue offline.",
);
const AUTH: Error = (
    503,
    "Spotify denied access. Check the shop’s app credentials and Spotify access.",
);
const ALBUM: &str = "https://open.spotify.com/album/";
const TOKEN: &str = "https://accounts.spotify.com/api/token";

fn album_id(url: &str) -> Option<&str> {
    if url.contains('#') || url.bytes().any(|b| b.is_ascii_control() || b == b' ') {
        return None;
    }
    let path = url.strip_prefix(ALBUM)?.split('?').next()?;
    let id = path.strip_suffix('/').unwrap_or(path);
    (id.len() == 22 && id.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(id)
}

pub(super) fn lookup(body: &mut dyn Read) -> Result<String, Error> {
    let mut url = String::new();
    body.take(2049)
        .read_to_string(&mut url)
        .map_err(|_| INVALID)?;
    if url.len() > 2048 {
        return Err(INVALID);
    }
    let id = album_id(&url).ok_or(INVALID)?;
    let setting = |key| {
        env::var(key).ok().filter(|s| !s.trim().is_empty())
        .ok_or((503, "Spotify lookup is off. Set SPOTIFY_CLIENT_ID and SPOTIFY_CLIENT_SECRET and restart the shop."))
    };
    let client = setting("SPOTIFY_CLIENT_ID")?;
    let secret = setting("SPOTIFY_CLIENT_SECRET")?;
    let agent: Agent = Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(6)))
        .build()
        .into();
    fetch(id, &client, &secret, |request| {
        agent.run(request).map_err(|_| UNAVAILABLE)
    })
}

fn fetch(
    id: &str,
    client: &str,
    secret: &str,
    mut send: impl FnMut(Request<&'static str>) -> Result<Response<Body>, Error>,
) -> Result<String, Error> {
    let basic = STANDARD.encode(format!("{client}:{secret}"));
    let auth = Request::post(TOKEN)
        .header("Authorization", format!("Basic {basic}"))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .map_err(|_| AUTH)?;
    let auth = read_json(send(auth)?, true)?;
    let token = nonempty(&auth["access_token"]).ok_or(AUTH)?;
    let album = Request::get(format!("https://api.spotify.com/v1/albums/{id}?market=US"))
        .header("Authorization", format!("Bearer {token}"))
        .body("")
        .map_err(|_| AUTH)?;
    let album = read_json(send(album)?, false)?;
    let name = nonempty(&album["name"]).ok_or(UNAVAILABLE)?;
    let artists: Vec<_> = album["artists"]
        .as_array()
        .ok_or(UNAVAILABLE)?
        .iter()
        .filter_map(|artist| nonempty(&artist["name"]))
        .collect();
    if artists.is_empty() {
        return Err(UNAVAILABLE);
    }
    let image = album["images"]
        .as_array()
        .and_then(|images| {
            images
                .iter()
                .filter_map(|item| item["url"].as_str())
                .find_map(cover_request)
        })
        .and_then(|request| {
            // Keep the album link available even if the CDN fails.
            read_cover(send(request).ok()?)
        });
    Ok(
        json!({"name": name, "artists": artists, "url": format!("{ALBUM}{id}"), "image": image})
            .to_string(),
    )
}

fn cover_request(url: &str) -> Option<Request<&'static str>> {
    let key = url.strip_prefix("https://i.scdn.co/image/")?;
    if key.is_empty() || key.len() > 128 || !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    // Never forward API authorization to the image service.
    Request::get(format!("https://i.scdn.co/image/{key}"))
        .body("")
        .ok()
}

fn read_cover(mut response: Response<Body>) -> Option<String> {
    if response.status() != 200 {
        return None;
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES as u64)
        .read_to_vec()
        .ok()?;
    let mime = match image::guess_format(&bytes).ok()? {
        image::ImageFormat::Png => "image/png",
        image::ImageFormat::Jpeg => "image/jpeg",
        _ => return None,
    };
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

fn nonempty(value: &Value) -> Option<&str> {
    value.as_str().filter(|s| !s.trim().is_empty())
}

fn read_json(mut response: Response<Body>, auth: bool) -> Result<Value, Error> {
    match response.status().as_u16() {
        200 => (),
        400 if auth => return Err(AUTH),
        401 | 403 => return Err(AUTH),
        404 if !auth => {
            return Err((
                404,
                "Album not found in the US catalog. Check the Spotify link.",
            ));
        }
        429 => return Err((429, "Spotify request limit reached. Try again later.")),
        _ => return Err(UNAVAILABLE),
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024)
        .read_to_vec()
        .map_err(|_| UNAVAILABLE)?;
    serde_json::from_slice(&bytes).map_err(|_| UNAVAILABLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "0123456789AbCdEfGhIjKl";

    #[test]
    fn accepts_album_and_share_links() {
        for suffix in ["", "/", "?si=abc-123", "/?si=abc"] {
            let url = format!("https://open.spotify.com/album/{ID}{suffix}");
            assert_eq!(album_id(&url), Some(ID));
        }
    }

    #[test]
    fn rejects_lookalikes_and_invalid_paths() {
        for prefix in [
            "http://open.spotify.com/album/",
            "https://open.spotify.com.example.org/album/",
            "https://open.spotify.com@evil.test/album/",
            "https://evil.test@open.spotify.com/album/",
            "https://open.spotify.com:443/album/",
            "https://open.spotify.com/track/",
            "https://open.spotify.com/playlist/",
            "spotify:album:",
        ] {
            assert_eq!(album_id(&format!("{prefix}{ID}")), None);
        }
        for id in [
            "",
            "short",
            &format!("{ID}0"),
            &format!("{ID}/tracks"),
            &format!("{ID}#fragment"),
            "0123456789AbCdEfGhIjK-",
            "0123456789AbCdEfGhI/../",
        ] {
            assert_eq!(
                album_id(&format!("https://open.spotify.com/album/{id}")),
                None
            );
        }
    }

    fn response(status: u16, data: Value) -> Response<Body> {
        Response::builder()
            .status(status)
            .body(Body::builder().data(data.to_string()))
            .unwrap()
    }

    #[test]
    fn returns_album_details_and_downloads_only_trusted_art() {
        let png = include_bytes!("../../tests/cover.png");
        for (images, expected) in [
            (json!([]), Value::Null),
            (
                json!([{"url":"https://i.scdn.co.evil.test/image/a"}]),
                Value::Null,
            ),
            (
                json!([{"url":"https://i.scdn.co/image/abc123"}]),
                json!(format!("data:image/png;base64,{}", STANDARD.encode(png))),
            ),
        ] {
            let result = fetch(ID, "app", "secret", |request| {
                if request.method() == "POST" {
                    assert_eq!(request.uri(), TOKEN);
                    assert_eq!(request.headers()["Authorization"], format!("Basic {}", STANDARD.encode("app:secret")));
                    assert_eq!(*request.body(), "grant_type=client_credentials");
                    return Ok(response(200, json!({"access_token":"test-token"})));
                }
                assert_eq!(request.method(), "GET");
                if request.uri() == "https://i.scdn.co/image/abc123" {
                    assert!(!request.headers().contains_key("Authorization"));
                    return Ok(Response::new(Body::builder().data(png.to_vec())));
                }
                assert_eq!(request.uri().to_string(), format!("https://api.spotify.com/v1/albums/{ID}?market=US"));
                assert_eq!(request.headers()["Authorization"], "Bearer test-token");
                Ok(response(200, json!({
                    "name":"<Album>", "artists":[{"name":"First"},{"name":"Second"}],
                    "images":images, "external_urls":{"spotify":"https://evil.test"}, "private":"ignored"
                })))
            }).unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(&result).unwrap(),
                json!({
                    "name":"<Album>", "artists":["First","Second"], "url":format!("{ALBUM}{ID}"), "image":expected
                })
            );
        }
    }

    #[test]
    fn invalid_art_is_unavailable() {
        assert!(cover_request("https://i.scdn.co/image/../other").is_none());
        assert!(read_cover(response(200, json!("not an image"))).is_none());
        assert!(read_cover(response(302, Value::Null)).is_none());
    }

    #[test]
    fn failures_never_echo_provider_responses() {
        for (token_status, album_status, expected) in [
            (400, None, 503),
            (429, None, 429),
            (200, Some(401), 503),
            (200, Some(403), 503),
            (200, Some(404), 404),
            (200, Some(429), 429),
            (200, Some(302), 502),
            (200, Some(200), 502),
        ] {
            let mut replies = [Some(token_status), album_status].into_iter().flatten();
            let (status, message) = fetch(ID, "app", "secret", |_| {
                Ok(response(
                    replies.next().unwrap(),
                    json!({"access_token":"sensitive"}),
                ))
            })
            .unwrap_err();
            assert_eq!(status, expected);
            assert!(!message.contains("sensitive"));
            assert_eq!(replies.next(), None);
        }
    }
}
