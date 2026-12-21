# SpotiBuy maintenance

The shop now opens in Lifelike (PNG) mode. A shop-wide switch and product-level switches keep Design (SVG) available. Individual downloads use the visible preview. ZIPs can keep the saved formats or use one format for every item. The [storefront](../README.md#open-the-local-storefront) and [CLI](../README.md#render-from-the-command-line) render tees, posters, vinyl sleeves and cassettes. The shop supports three colors, local covers, optional Spotify imports and ZIP downloads. The CLI keeps its SVG default and accepts `--format png`.

## Verification

Run `bash scripts/verify.sh` on stable Rust. It checks formatting, Clippy, unit and CLI tests, and a release build. The CLI tests compare each demo with its checked-in SVG. See [AGENTS.md](../AGENTS.md) for regeneration instructions.

For browser coverage, run these commands from the repository root with a Python 3 virtual environment active. Skip the browser installation if `chromium` is on PATH.

```sh
python -m pip install playwright
python -m playwright install chromium
cargo build --locked
python tests/storefront.py
```

Each scenario starts a fresh local shop without Spotify credentials.

- **Previews** exercise all four products, a landscape upload, long titles, enlarged views, all three colors, a rejected replacement and desktop and narrow layouts.
- **Checkout** checks per-item switches, direct downloads, duplicate entries, a title containing markup, reload, removal, mixed and single-format ZIP bytes against the previews, and empty-cart handling.
- **Spotify** checks invalid links and disabled lookup against the server. Chromium supplies synthetic results for missing artwork, rate limiting and import. The test checks the uploaded bytes and compares all four imported SVGs with their previews byte for byte in the downloaded ZIP.

Linux verification passed the Rust suite and all three Chromium scenarios. The desktop and narrow layouts and all four Lifelike products were visually checked. All four 800 × 900 SVG demos and shop screenshots were regenerated for Velvet Bloom’s *Afterglow*. The upload examples show Tidal Hours’ *Below the Horizon*. Both covers are original AI-generated illustrations. Live Spotify access was not tested. For a live check, follow the [setup guide](../README.md#look-up-an-album-on-spotify) with an authorized album available in the US.

GitHub Actions runs `rust` and `windows-unit` on PRs and pushes to main. Run Chromium separately. Dependabot checks Cargo and GitHub Actions weekly.

## Operating limits

Use a single tab per process. Restarting clears the design and cart. Spotify requests and ZIP generation can briefly block other actions. SVG text uses system fonts. PNG text uses bundled DejaVu Sans Bold, with limited script and emoji coverage. Replacing a studio background requires realigning its print and checking all three colors. See [architecture](ARCHITECTURE.md) for the local trust boundary and memory limits.
