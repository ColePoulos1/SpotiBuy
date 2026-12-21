# Architecture decisions

## Rust package

The library and CLI share one package so a new contributor can follow a request end to end. The CLI in `src/main.rs` accepts a product alone or a product with a complete set of local cover options. It reads at most 8 MiB plus one overflow byte, preserves native file paths and writes a completed 800 × 900 SVG by default or a 1400 × 1400 PNG with `--format png`. Usage errors exit with code 2. Input failures exit with code 1 and identify the path on stderr.

## One design across surfaces

`Design::demo()` selects the bundled Afterglow JPEG, embedded as a data URL with vector captions. `Design::from_cover(bytes, artist, album)` validates untrusted input and prepares the print once. Its fields are private so callers cannot inject markup. Pass the same design to `render` for each product. The CLI and HTTP routes share `parse_product`. The cart uses the same identifiers in its JSON and ZIP manifest.

| Identifier | Rust variant | Print placement |
| --- | --- | --- |
| `tee` | `Product::Tee` | Chest of the tour tee |
| `poster` | `Product::Poster` | Face of the art print |
| `vinyl` | `Product::Vinyl` | Square sleeve in front of the record |
| `cassette` | `Product::Cassette` | J-card insert above the tape |

Each surface defines its shape, label and placement transform. `render_demo` remains available for existing callers.

`src/cover.rs` accepts only PNG and JPEG bytes, checks end markers and configures the image decoder before pixel allocation. The 4096-pixel axis limits are strict. The 128 MiB decoder budget is a best-effort allocation limit, not a process memory cap. Encoding the decoded pixels as PNG discards source metadata. For uploads, only base64 from that encoder enters the image reference. SVG centers the image with `xMidYMid meet`.

The renderer escapes XML text and shortens visible captions at grapheme boundaries before escaping. Font availability varies by machine. Test markup and embedded pixels deterministically, then inspect the previews in a browser.

## Lifelike rendering

`Design::render_png` in `src/studio` places the shared print on one of four original, AI-generated blank product backgrounds. The JPEGs and [licensed DejaVu Sans Bold](../src/studio/FONT-LICENSE.txt) are compiled into the binary. No image generation service or installed fonts are needed at runtime. The coordinates match these specific 1400 × 1400 images.

The renderer uses resvg to rasterize only an internal template containing escaped captions and the validated print. External file resolution is disabled. A premultiplied layer preserves transparency, with local brightness used to carry cotton folds, paper texture and plastic highlights into the ink. Surface color affects the fabric, frame print lettering, jacket and vinyl, or tape and insert. The same renderer produces CLI, HTTP and ZIP bytes.

## Local storefront

`spotibuy shop` runs a single-user HTTP adapter in `src/shop/mod.rs`. Rust embeds the HTML, CSS and JavaScript at build time. No JavaScript build or external service is required. The process binds IPv4 loopback on an OS-assigned port, checks Host and requires a matching Origin for edits. It serves only explicit routes and disables caching. Anyone with local process access may reach this unauthenticated session. Keep it off shared networks and avoid concurrent tabs.

The server starts with `Design::demo()`. The form posts raw file bytes and base64-encoded UTF-8 names in two headers to preserve Unicode. The adapter bounds the read and validates both names before replacing the current value with a successful `Design::from_cover` result. The browser reads the collection title as plain text and inserts it with `textContent`.

The page tracks the surface color and each card’s format. Changing the whole shop replaces all formats. Changing one in the dialog updates only that card. The page decodes all requested blobs before swapping them in and revokes superseded URLs. The dialog and its download link share the card’s blob. Preview URLs such as `GET /tee/ink.png` and `GET /tee/ink.svg` map to closed enums. Extensionless URLs retain SVG behavior.

## Download checkout

The server owns one in-memory `Cart`. `GET /cart` lists entries in insertion order. `POST /cart/{product}/{color}.{format}` uses the preview variant parser. Each entry saves a clone of the immutable design (shared artwork via Arc), color, product and format. Subsequent edits cannot affect that snapshot. Monotonic IDs distinguish duplicates. `POST /remove/{id}` removes one entry. Both mutations return the updated list.

`POST /download` renders each snapshot in its saved format. `POST /download/png` and `POST /download/svg` override the format for that request. Only IDs and known extensions enter filenames. JSON serialization keeps titles inside strings. The server assembles the ZIP in memory, one image at a time. Empty carts and oversized exports return 409.

Limits are 100 items and 128 MiB of print data (each copy counts), plus a separate 128 MiB limit on the sum of rendered file sizes. Current design, transient raster buffers, metadata and ZIP buffering require additional memory. Rendering runs on the single request loop and large exports can delay other requests.

## Spotify album imports

[Optional setup](../README.md#look-up-an-album-on-spotify) uses the [Client Credentials flow](https://developer.spotify.com/documentation/web-api/tutorials/client-credentials-flow) for [Get Album](https://developer.spotify.com/documentation/web-api/reference/get-an-album). An app token has no listener country, so the shop selects the US market. Spotify requires [Premium and Web API access](https://developer.spotify.com/documentation/web-api/concepts/apps). Review the [developer policy](https://developer.spotify.com/policy) and [design guidelines](https://developer.spotify.com/documentation/design) before changing how results are used.

`POST /spotify` passes the same Host and Origin checks as uploads. The adapter in `src/shop/spotify.rs` reads at most 2,048 bytes plus one overflow byte and extracts 22 ASCII letters or digits from the exact HTTPS album path before reading environment variables. Share parameters are discarded. It obtains a fresh token from accounts.spotify.com and requests metadata from api.spotify.com. Hosts are fixed, redirects disabled and JSON limited to 1 MiB per response. Each call has a six-second timeout. The single request loop can briefly delay other actions during lookup. There is no automatic retry, token cache or raw provider error logging.

The adapter accepts only alphanumeric image keys under `https://i.scdn.co/image/`. It fetches the cover without authorization headers, bounds the response to the upload limit and accepts PNG or JPEG signatures. The page receives album and artist names, a canonical link and an optional image data URL. Missing or unreadable art leaves a text reference with a link and the [official Spotify logo](https://developer.spotify.com/images/guidelines/design/2024-spotify-full-logo.zip) served locally from `src/shop/spotify-logo.svg`.

**Use this album** creates a browser File from the original bytes, fills the editable fields and submits the existing upload form. The normal server-side validation, decode limits and PNG re-encoding still apply. Products and ZIP entries use the same embedded pixels and titles as local uploads. No network connection is needed after import.
