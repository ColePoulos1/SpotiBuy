# SpotiBuy 2.0 handoff

## Current baseline

The [local storefront](../README.md#open-the-local-storefront) and offline SVG CLI share the Rust renderer. Run `cargo run --locked -- shop` and open the printed address. One process owns one design. A reload retains the design and resets the palette to Ink. Restart to restore the demo. See [architecture](ARCHITECTURE.md#local-storefront) for the HTTP and artwork boundaries.

## Verification

Run `bash scripts/verify.sh` and the regeneration commands in [AGENTS.md](../AGENTS.md). For the separate browser test, use Python 3 in a virtual environment from the repository root. Skip the Chromium install if `chromium` is on PATH.

```sh
python -m pip install playwright
python -m playwright install chromium
cargo build --locked
python tests/storefront.py
```

The test starts and stops its own shop. It checks the demo, a single upload of `tests/cover.png`, enlarged previews of both products, matching artwork and titles, all three colors and a fresh render after an invalid replacement. It also checks rejection of unknown colors and foreign POST origins.

Local Linux verification passed formatting, Clippy, six unit tests, four CLI tests, the release build and the Chromium interaction test. Regenerating the original demo SVGs produced no diff. Inspected both cards and enlarged products in Chromium and checked the narrow layout. Hosted rust and windows-unit results are on the PR. CI does not run the Python test.

Remaining limitations include system fonts, camera orientation metadata and static-only covers. Use one tab per shop process. There is no persistent storage, cart or provider integration.

## Next PR — Download checkout

Start with a failing browser test that adds the same tee twice and a different poster, removes one tee, then downloads and inspects a single archive. Also cover an empty cart.

1. Keep the cart in memory. Capture the design, product and color at add time so edits to the current collection cannot change earlier items. Decide how to identify duplicate entries for removal.
2. Offer add, remove and download controls. Keep the fictional shop notice visible. Never ask for payment, shipping or account information.
3. Export standalone SVGs using the shared renderer. Generate unique safe filenames independent of user input. Include a manifest mapping each entry to its product, color and design. Test duplicate items, hostile names and archive contents.
4. Verify the CLI and browser flow, document the archive format and advance this handoff to Spotify lookup.

## Following milestones

| Milestone | Acceptance criteria |
| --- | --- |
| Spotify lookup | Validate an album URL locally, fetch from a fixed Spotify endpoint, show an attributed album reference and keep independent artwork selection. Test invalid links, missing art, auth failures and rate limits with mocks. |
| More products | Add a vinyl sleeve and cassette using the same design. Verify layout at thumbnail and export sizes. |

## Repository operations

Verify runs on PRs and pushes to main. The intended main rules require PRs with zero mandatory reviewers, passing rust and windows-unit jobs, and block deletion and force pushes. Check GitHub Settings → Rules for live enforcement. Coordinate check renames with ruleset updates.

Dependabot checks Cargo and GitHub Actions weekly. Review dependency changes manually for now. Revisit Paparr-style automatic merging after coverage includes local file handling and export behavior.
