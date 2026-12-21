# SpotiBuy 2.0 handoff

## Current baseline

The offline Rust CLI supports the built-in collection and local PNG/JPEG designs. See [README](../README.md) for commands, limits and example output. The original demo previews are unchanged. The custom examples use the original sunset in `tests/cover.png`. Run the README loop from the repository root and copy its two outputs to `docs/images/` to refresh them.

Local verification covered formatting, Clippy, five unit tests, four CLI tests and the release build with `bash scripts/verify.sh`. The CLI tests compare the demo files, exercise invalid inputs, move both products away from their sources, delete the sources, parse XML and compare embedded pixels for both formats. All four examples were inspected in offline Chromium. Check the PR for the hosted rust and windows-unit results.

Remaining gaps include system font differences, camera orientation metadata and animated covers. Only static pixels are exported. There is no storefront, persistent state or provider integration.

## Next PR — Local storefront

Start with a failing interaction test that chooses `tests/cover.png` once, switches from tee to poster, changes the product color and returns to the tee. Verify the artwork and names survive without reopening the file.

1. Pick a local UI adapter and document how to launch it. Keep the CLI and offline demo working. Label the shop as fictional and make clear that nothing can be purchased.
2. Keep one validated `Design` in memory. Use `Design::from_cover` for custom artwork and `Design::demo` for a starting collection. Show input errors without losing the previous valid design.
3. Show both products and let the visitor open a large preview. Add a small palette of trusted surface colors to the renderer, preserving the current default and keeping color independent of the artwork.
4. Test switching products, inspecting a preview, changing color and recovering from a bad file. Run the standard verification and inspect both product sizes. Record the UI test command here.

Done when someone can choose artwork once, browse both products, enlarge a preview and change color offline without losing the design. Leave cart and archive work for the next milestone.

## Following milestones

| Milestone | Acceptance criteria |
| --- | --- |
| Download checkout | Add and remove variants, then download one archive with unique safe filenames and a manifest. Test duplicate items and empty carts. Never ask for payment or shipping details. |
| Spotify lookup | Validate an album URL locally, fetch from a fixed Spotify endpoint, show an attributed album reference and keep independent artwork selection. Test invalid links, missing art, auth failures and rate limits with mocks. |
| More products | Add a vinyl sleeve and cassette using the same design. Verify layout at thumbnail and export sizes. |

## Repository operations

Verify runs on PRs and pushes to main. The intended main rules require PRs with zero mandatory reviewers, passing rust and windows-unit jobs, and block deletion and force pushes. Check GitHub Settings → Rules for live enforcement. Coordinate check renames with ruleset updates.

Dependabot checks Cargo and GitHub Actions weekly. Review dependency changes manually for now. Revisit Paparr-style automatic merging after coverage includes local file handling and export behavior.
