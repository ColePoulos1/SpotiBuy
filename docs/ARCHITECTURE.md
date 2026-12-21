# Architecture decisions

## Start with one Rust package

The library and CLI share one package so a new contributor can follow a request end to end. The CLI in `src/main.rs` accepts a product alone or a product with a complete set of local cover options. It reads at most 8 MiB plus one overflow byte, preserves native file paths and writes only a completed 800 × 900 SVG. Usage errors exit with code 2. Input failures exit with code 1 and identify the path on stderr.

## One design across surfaces

`Design::demo()` selects the original vector print. `Design::from_cover(bytes, artist, album)` validates untrusted input and prepares the print once. Its fields are private so callers cannot inject markup. Call `design.render(Product::Tee)` and `design.render(Product::Poster)` on the same value. Each surface defines its shape, label and placement transform. `render_demo` remains available for existing callers.

`src/cover.rs` accepts only PNG and JPEG bytes, checks end markers and configures the image decoder before pixel allocation. The 4096-pixel axis limits are strict. The 128 MiB decoder budget is a best-effort allocation limit, not a process memory cap. Encoding the decoded pixels as PNG discards source metadata. Only base64 from that encoder enters the image reference. SVG centers the image with `xMidYMid meet`.

The renderer escapes XML text and shortens visible captions at grapheme boundaries before escaping. Font availability varies by machine. Test markup and embedded pixels deterministically, then inspect the previews in a browser.

## Next boundary

The storefront should request mockups from the same renderer. Start with a local process and in-memory cart. Choose between a web adapter and desktop shell once the local design API works. A database and accounts can wait until a specific persistence need appears.

## Spotify is a discovery feature

Use a Spotify album link to find and display the record alongside the design tools. Keep Spotify responses separate from user-created design inputs. Display provider art unchanged with attribution and a link back. Do not include provider images or metadata in merchandise exports. Use original art or files the user has permission to transform.

Review [Spotify design guidelines](https://developer.spotify.com/documentation/design) and [developer policy](https://developer.spotify.com/policy) before implementing lookup. Confirm current API access and permitted use first. Keep credentials out of clients, logs and source control. If lookup is unavailable, the local flow must still work.
