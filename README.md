# SpotiBuy

An imaginary merch store for your favorite records. The goal is to pick an album, design a small collection, and check out by downloading the mockups. Everything is fictional. No payments, orders, or fulfillment.

<img src="docs/images/tee.svg" width="44%" alt="Night Transit tour shirt"> <img src="docs/images/poster.svg" width="44%" alt="Matching Last Train poster">

## Try the first collection

The Rust starter renders two standalone SVGs for *Last Train* by Night Transit, a fictional release with original art. It works offline. Custom uploads, Spotify lookup, and the storefront are planned.

Install [stable Rust](https://rustup.rs/) with the default profile. In Bash, run either command and open the resulting file in a browser.

```sh
cargo run --locked -- tee > shirt.svg
cargo run --locked -- poster > print.svg
```

The CLI writes SVG to stdout. Choose fresh filenames since redirection replaces existing files. Run `bash scripts/verify.sh` for formatting, Clippy, tests, and a release build.

## Continue development

- [Handoff and roadmap](docs/HANDOFF.md) covers the next PR and acceptance criteria.
- [Architecture](docs/ARCHITECTURE.md) explains the artwork and Spotify boundaries.
- [Agent guide](AGENTS.md) covers workflow, tests, and project rules.
- [Original Angular and ASP.NET project](https://github.com/ColePoulos1/SpotiBuy/tree/5d40bf99fe78c0060580e4f5bc35144592f7f5ca) remains in this repository's history.
