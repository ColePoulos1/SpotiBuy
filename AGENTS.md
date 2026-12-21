# Working on SpotiBuy

Read README.md, docs/HANDOFF.md and docs/ARCHITECTURE.md before making changes. Work from current main on a feature branch. Keep each PR focused on one observable outcome. Preserve the historical commits.

## Map

- src/lib.rs owns product definitions and pure rendering. Keep network, filesystem and argument parsing outside it.
- src/main.rs translates CLI arguments into a product and reports usage errors.
- src/shop/ owns the loopback storefront. Run the browser test in docs/HANDOFF.md after UI changes.
- tests/cli.rs exercises the compiled binary. Add unit tests near the logic they cover.
- docs/images contains generated examples. Edit the renderer and regenerate all four examples when changing the demo.
- .github/workflows/verify.yml runs rust and windows-unit. Preserve required job names and run them on every PR, including docs changes.

## Verify

Use current stable Rust with rustfmt and clippy. Run these commands from the repository root in Bash or Git Bash.

```sh
bash scripts/verify.sh
for product in tee poster vinyl cassette; do
  cargo run --quiet --locked -- "$product" > "docs/images/$product.svg"
done
git diff -- docs/images
```

Inspect all four previews in a browser after visual changes. Commit intentional changes only. Keep Cargo.lock tracked. Use synthetic fixtures and mock provider responses. Tests must work without Spotify credentials. Add regression coverage for each fixed bug.

## Invariants

Keep the demo fully offline and deterministic. Treat user text and files as untrusted. Never embed arbitrary SVG markup, remote image references, or secret values. Only original or independently authorized artwork enters the design pipeline. No real checkout, payment data, or order processing.

Update docs/HANDOFF.md when a milestone lands. Record what was tested, remaining gaps, and any agreed follow-up. Explain architectural changes in docs/ARCHITECTURE.md.
