# SpotiBuy 2.0 handoff

## Current baseline

The [local storefront](../README.md#open-the-local-storefront) and offline SVG CLI share the Rust renderer. Run `cargo run --locked -- shop` and open the printed address. One process owns one design and one [download cart](../README.md#download-a-collection). A reload retains both and resets the palette to Ink. Restart to restore the demo and empty the cart. See [architecture](ARCHITECTURE.md#local-storefront) for the HTTP and artwork boundaries.

[Spotify lookup](../README.md#look-up-an-album-on-spotify) is optional. Lookup leaves the design alone until **Use this album** applies the cover and names through the standard design form. After import the previews, color changes and cart work offline. See [Spotify album imports](ARCHITECTURE.md#spotify-album-imports).

## Verification

Run `bash scripts/verify.sh` and the regeneration commands in [AGENTS.md](../AGENTS.md). For the separate browser test, use Python 3 in a virtual environment from the repository root. Skip the Chromium install if `chromium` is on PATH.

```sh
python -m pip install playwright
python -m playwright install chromium
cargo build --locked
python tests/storefront.py
```

Each scenario starts and stops its own shop. The preview scenario checks the demo, a single upload of `tests/cover.png`, enlarged previews of both products, matching artwork and titles, all three colors and a fresh render after an invalid replacement. It also checks rejection of unknown colors and foreign POST origins.

The checkout scenario adds two identical demo tees and a Forest poster with a hostile title, reloads, removes the first tee and inspects one ZIP. It compares each SVG byte for byte with its original preview, checks the filenames and manifest, and empties the cart. Empty downloads are disabled in the page and rejected by the server.

The lookup scenario strips credentials from the shop environment. It exercises invalid links, foreign origins and disabled lookup on the real server, then intercepts the lookup response in Chromium. It checks attributed text, absent art and a rate limit, unchanged draft fields before selection, exact cover bytes posted on selection, embedded previews and a ZIP containing both demo and imported designs. Rust tests inject synthetic token, album and cover responses into the adapter.

Local Linux verification passed formatting, Clippy, unit and CLI tests, a release build and all three Chromium scenarios. Inspected desktop and narrow layouts and both enlarged products. Regenerating the demo SVGs produced no diff. CI runs rust and windows-unit on PRs. Run the Python scenarios separately.

Live Spotify credentials were not used. For a live smoke test follow the README setup, look up an album available in the US and follow its link. Lookup and ZIP generation can temporarily block other requests. Other limitations include one tab per process, system fonts, static covers, camera orientation metadata and no persistent storage.

## Next PR — More products

1. Add a vinyl sleeve and cassette to `Product` and the surface definitions in `src/lib.rs`. Render both from the existing demo and uploaded designs with all three colors. Preserve tee and poster output.
2. Extend CLI parsing, usage and integration tests. Update the shop variant parser, product labels, preview cards, enlarged views, cart and ZIP manifest mapping. Check for assumptions about exactly two previews in `shop.js` and the browser tests.
3. Verify all four products together at desktop and narrow thumbnail sizes and at full SVG export size. Check long titles, a non-square upload, color changes and exact preview-to-ZIP matches. Check that a Spotify import works across all four products through the same upload path.
4. Update README examples and product names, rerun verification and record the next agreed milestone here. No further milestone is currently specified.

## Repository operations

Verify runs on PRs and pushes to main. The intended main rules require PRs with zero mandatory reviewers, passing rust and windows-unit jobs, and block deletion and force pushes. Check GitHub Settings → Rules for live enforcement. Coordinate check renames with ruleset updates.

Dependabot checks Cargo and GitHub Actions weekly. Review dependency changes manually for now. Revisit Paparr-style automatic merging after coverage includes local file handling and export behavior.
