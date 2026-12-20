# SpotiBuy 2.0 handoff

## Current baseline

The first Rust commit replaces the legacy app. The two demo products share one design. Both SVG previews were rendered and visually checked. Local verification covers formatting, lint, three tests and a release build. There is no live provider, server, account setup, or persistent state.

## Next PR — Design a collection from a local cover

Start with a failing CLI test for this proposed interface.

```sh
cargo run -- tee --cover cover.png --artist "Night Transit" --album "Last Train" > custom.svg
```

1. Extract the design and product surface from render_demo. Keep the existing one-argument commands working.
2. Accept PNG and JPEG via explicit local paths. Limit compressed bytes and decoded dimensions before full allocation. Reject malformed files and unsupported formats. Document limits and how non-square images fit.
3. Render the same input on both products. Embed the image, escape XML text, and handle long titles and Unicode. Keep filesystem errors actionable on stderr with nonzero status and no partial SVG.
4. Test with a tiny original fixture, invalid bytes, oversized dimensions, missing files, and text containing XML special characters. Parse output as XML and verify it still works after moving it away from the source file.

Done when both custom products open offline, the original previews remain reproducible, and both CI jobs pass. Include example output in the PR.

## Following milestones

| Milestone | Acceptance criteria |
| --- | --- |
| Local storefront | Choose artwork once, browse both products, inspect a large preview, and change a color without losing the design. Show a clear fictional shop label. |
| Download checkout | Add and remove variants, then download one archive with unique safe filenames and a manifest. Test duplicate items and empty carts. Never ask for payment or shipping details. |
| Spotify lookup | Validate an album URL locally, fetch from a fixed Spotify endpoint, show an attributed album reference and keep independent artwork selection. Test invalid links, missing art, auth failures and rate limits with mocks. |
| More products | Add a vinyl sleeve and cassette using the same design. Verify layout at thumbnail and export sizes. |

## Repository operations

Verify runs on PRs and pushes to main. The intended main rules require PRs with zero mandatory reviewers, passing rust and windows-unit jobs, and block deletion and force pushes. Check GitHub Settings → Rules for live enforcement. Coordinate check renames with ruleset updates.

Dependabot checks Cargo and GitHub Actions weekly. Review dependency changes manually for now. Revisit Paparr-style automatic merging after coverage includes local file handling and export behavior.
