# Architecture decisions

## Start with one Rust package

The library and CLI share one package so a new contributor can follow a request end to end. The CLI in `src/main.rs` accepts a product alone or a product with a complete set of local cover options. It reads at most 8 MiB plus one overflow byte, preserves native file paths and writes only a completed 800 × 900 SVG. Usage errors exit with code 2. Input failures exit with code 1 and identify the path on stderr.

## One design across surfaces

`Design::demo()` selects the original vector print. `Design::from_cover(bytes, artist, album)` validates untrusted input and prepares the print once. Its fields are private so callers cannot inject markup. Call `design.render(Product::Tee)` and `design.render(Product::Poster)` on the same value. Each surface defines its shape, label and placement transform. `render_demo` remains available for existing callers.

`src/cover.rs` accepts only PNG and JPEG bytes, checks end markers and configures the image decoder before pixel allocation. The 4096-pixel axis limits are strict. The 128 MiB decoder budget is a best-effort allocation limit, not a process memory cap. Encoding the decoded pixels as PNG discards source metadata. Only base64 from that encoder enters the image reference. SVG centers the image with `xMidYMid meet`.

The renderer escapes XML text and shortens visible captions at grapheme boundaries before escaping. Font availability varies by machine. Test markup and embedded pixels deterministically, then inspect the previews in a browser.

## Local storefront

`spotibuy shop` runs a single-user HTTP adapter in `src/shop/mod.rs`. Rust embeds the HTML, CSS and JavaScript at build time. No JavaScript build or external service is required. The process binds IPv4 loopback on an OS-assigned port, checks Host and requires a matching Origin for edits. It serves only explicit routes and disables caching. Anyone with local process access may reach this unauthenticated session. Keep it off shared networks and avoid concurrent tabs.

The server starts with `Design::demo()`. The form posts raw file bytes and base64-encoded UTF-8 names in two headers to preserve Unicode. The adapter bounds the read and validates both names before replacing the current value with a successful `Design::from_cover` result. The browser reads the collection title as plain text and inserts it with `textContent`.

The selected color lives in the page. Product and color paths map to closed Rust enums. `Design::render_in` sets only the surface fill and `render` defaults to Ink. The page decodes both SVG blobs before replacing the pair, revokes superseded URLs and reuses the selected image for the dialog. Changing color needs no file read or upload.

## Download checkout

The server owns one in-memory `Cart` beside the current design. `GET /cart` lists entries in insertion order. `POST /cart/{product}/{color}` uses the preview route’s variant parser and calls `Design::render_in` immediately. Each entry owns its SVG and plain title, so subsequent uploads and palette changes cannot affect it. A monotonically increasing ID distinguishes duplicates. `POST /remove/{id}` removes only that entry. Both mutations return the updated list with IDs, product, color and design title.

`POST /download` requires the same Origin check as edits. An empty cart returns 409. Otherwise the server builds the [ZIP](../README.md#download-a-collection) in memory before sending it as an attachment. Only numeric IDs enter SVG filenames. JSON serialization keeps untrusted titles inside strings. No temporary files or user paths are needed.

The cart limits retained SVG data to 128 MiB and 100 entries. Each copy counts separately. Rendering, the current design and buffering a complete ZIP require additional memory. The single request loop handles other requests after the export finishes.

## Spotify is a discovery feature

Use a Spotify album link to find and display the record alongside the design tools. Keep Spotify responses separate from user-created design inputs. Display provider art unchanged with attribution and a link back. Do not include provider images or metadata in merchandise exports. Use original art or files the user has permission to transform.

Review [Spotify design guidelines](https://developer.spotify.com/documentation/design) and [developer policy](https://developer.spotify.com/policy) before implementing lookup. Confirm current API access and permitted use first. Keep credentials out of clients, logs and source control. If lookup is unavailable, the local flow must still work.
