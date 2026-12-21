# SpotiBuy 2.0 handoff

## Current baseline

The [local storefront](../README.md#open-the-local-storefront) and offline SVG CLI share the Rust renderer. Run `cargo run --locked -- shop` and open the printed address. One process owns one design and one [download cart](../README.md#download-a-collection). A reload retains both and resets the palette to Ink. Restart to restore the demo and empty the cart. See [architecture](ARCHITECTURE.md#local-storefront) for the HTTP and artwork boundaries.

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

Local Linux verification passed formatting, Clippy, unit and CLI tests, the release build and both Chromium scenarios. Inspected the desktop and narrow layouts and both enlarged previews. Regenerating the original demo SVGs produced no diff. See the PR for hosted rust and windows-unit results. CI does not run the Python test.

Remaining limitations include system fonts, camera orientation metadata and static-only covers. Use one tab per shop process. There is no persistent storage or provider integration. The ZIP is built in memory and can temporarily block previews. See [checkout architecture](ARCHITECTURE.md#download-checkout).

## Next PR — Spotify lookup

1. Review the [provider boundaries and policy links](ARCHITECTURE.md#spotify-is-a-discovery-feature) and confirm current Spotify access requirements. Keep the demo, manual upload, cart and CLI usable offline without credentials.
2. Start with failing tests for local album URL validation. Accept only supported Spotify album links. Reject other hosts, malformed IDs and non-album paths before making a request. Build the request from the validated ID and a fixed Spotify endpoint. Never fetch a user-supplied URL directly.
3. Isolate provider access behind a server-side adapter. Keep credentials out of client responses, source and logs. Use mock responses for success, missing art, authentication failures and rate limits. Show useful errors and preserve the current design and cart.
4. Display an attributed album reference with a link back to Spotify. Keep artwork selection independent. Verify in Chromium that lookup leaves previews and exported SVGs and manifests free of provider content. Document setup, rerun verification and advance this handoff to more products.

## Following milestones

| Milestone | Acceptance criteria |
| --- | --- |
| More products | Add a vinyl sleeve and cassette using the same design. Verify layout at thumbnail and export sizes. |

## Repository operations

Verify runs on PRs and pushes to main. The intended main rules require PRs with zero mandatory reviewers, passing rust and windows-unit jobs, and block deletion and force pushes. Check GitHub Settings → Rules for live enforcement. Coordinate check renames with ruleset updates.

Dependabot checks Cargo and GitHub Actions weekly. Review dependency changes manually for now. Revisit Paparr-style automatic merging after coverage includes local file handling and export behavior.
