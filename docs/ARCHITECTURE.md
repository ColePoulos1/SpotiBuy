# Architecture decisions

## Start with one Rust package

The library and CLI share one package so a new contributor can follow a request end to end. Today the CLI maps one argument to a Product. render_demo selects a surface and a print transform, then inserts the same vector design into either surface. The CLI emits one self-contained 800 × 900 viewBox on stdout. Invalid arguments return exit code 2 and usage on stderr.

SVG keeps the layouts inspectable and scalable. System fonts can vary across machines. Test deterministic markup and inspect previews visually before considering pixel snapshots. Keep the CLI as a reproducible reference when a UI is added.

## Next boundary

Introduce a design value containing display text and a validated artwork source. The demo can remain a trusted built-in variant. Local images should be decoded with limits and re-encoded as embedded PNG data. Escape text at the SVG boundary. Keep the renderer independent of file paths, credentials, HTTP clients, and web frameworks.

The storefront should request mockups from the same renderer. Start with a local process and in-memory cart. Choose between a web adapter and desktop shell once the local design API works. A database and accounts can wait until a specific persistence need appears.

## Spotify is a discovery feature

Use a Spotify album link to find and display the record alongside the design tools. Keep Spotify responses separate from user-created design inputs. Display provider art unchanged with attribution and a link back. Do not include provider images or metadata in merchandise exports. Use original art or files the user has permission to transform.

Review [Spotify design guidelines](https://developer.spotify.com/documentation/design) and [developer policy](https://developer.spotify.com/policy) before implementing lookup. Confirm current API access and permitted use first. Keep credentials out of clients, logs and source control. If lookup is unavailable, the local flow must still work.
