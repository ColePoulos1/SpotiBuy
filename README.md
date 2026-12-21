# SpotiBuy

An imaginary merch store for your favorite records. The goal is to pick an album, design a small collection, and check out by downloading the mockups. Everything is fictional. No payments, orders, or fulfillment.

<img src="docs/images/tee.svg" width="44%" alt="Night Transit tour shirt"> <img src="docs/images/poster.svg" width="44%" alt="Matching Last Train poster">

## Open the local storefront

Install [stable Rust](https://rustup.rs/) with the default profile. From the repository root run

```sh
cargo run --locked -- shop
```

Open the printed `http://127.0.0.1:…` address in a browser on the same computer. Select either product to enlarge it and press Escape to close. Choose Ink, Forest or Wine to recolor both products. To replace the demo, enter an artist and album (up to 128 UTF-16 units each), choose `tests/cover.png` or your own authorized cover, then select **Apply design**. An invalid file leaves your previous collection intact.

The first build needs dependencies. Once built, the shop works offline. Use one tab on a trusted computer. The process shares one design and cart across tabs. Reloading keeps both and resets the palette to Ink. Stopping the shop with Ctrl+C clears both.

## Look up an album on Spotify

This optional lookup needs internet access. The demo, uploads, cart, downloads and CLI work without a Spotify account or credentials. The first Rust build also needs a C compiler and may need CMake for the TLS library.

1. Use a Premium account with [Spotify Web API app access](https://developer.spotify.com/documentation/web-api/concepts/apps). In the [developer dashboard](https://developer.spotify.com/dashboard), create or select your own Web API app and find its Client ID and Client Secret. This uses app credentials for public metadata, with no listener login or callback.
2. Build first. In Bash, start the shop from a subshell so the credentials stay out of shell history and disappear when you stop the server.

```bash
cargo build --locked
(
  read -rp 'Spotify Client ID: ' SPOTIFY_CLIENT_ID
  read -rsp 'Spotify Client Secret: ' SPOTIFY_CLIENT_SECRET
  echo
  export SPOTIFY_CLIENT_ID SPOTIFY_CLIENT_SECRET
  ./target/debug/spotibuy shop
)
```

3. In **Spotify album**, paste an HTTPS link like `https://open.spotify.com/album/<22-character-ID>` and select **Look up album**. A trailing slash and share query such as `?si=…` are fine. Use the canonical album link for localized or shortened URLs. Select the result to listen on Spotify.

4. Choose **Use this album** to apply its cover and names to both products. You can edit the names or replace the image in the design form and select **Apply design** again. Add products to the cart and download as usual. Earlier cart items keep their original designs.

The shop looks up the album ID in the US catalog and downloads available artwork from Spotify’s image service. Looking up another record leaves your design intact. Once applied, the image is embedded in each SVG and the names appear in the ZIP manifest. Only use artwork you have permission to reproduce. Spotify access by itself does not grant reproduction rights.

If access fails, check your app and restart with the correct credentials. For a request limit, wait before retrying. You can continue designing offline.

## Download a collection

Choose **Add tee** or **Add poster** to save the current design and color. You can change the collection and add more mockups without changing earlier items. Each copy has its own **Remove** button. The cart holds up to 100 items and 128 MiB of rendered SVGs in total.

Select **Download ZIP** with at least one item in the cart. This saves `spotibuy.zip` and leaves the cart ready for another download. Extract the archive to open the standalone SVGs offline. The shop never takes payment or asks for personal details.

The ZIP contains one `item-<id>.svg` per entry and a UTF-8 `manifest.json` array in cart order. IDs start at 1 and can have gaps after removal. The design is the full collection title. For example, a cart containing one Forest tee produces this manifest.

```json
[
  {"file":"item-1.svg","product":"tee","color":"forest","design":"Night Transit — Last Train"}
]
```

Products are `tee` or `poster`. Colors are `ink`, `forest` or `wine`. The names and artwork you provide appear in the download, so check the contents before sharing.

## Render the first collection

The Rust starter renders two standalone SVGs for *Last Train* by Night Transit, a fictional release with original art. It works offline. You can also bring your own cover.

In Bash, run either command and open the resulting file in a browser.

```sh
cargo run --locked -- tee > shirt.svg
cargo run --locked -- poster > print.svg
```

The CLI writes SVG to stdout. Choose fresh filenames since redirection replaces existing files. Run `bash scripts/verify.sh` for formatting, Clippy, tests, and a release build.

## Make a collection from a local cover

Use artwork you created or have permission to transform. Try the included original landscape image, then substitute your own PNG or JPEG path and names.

```sh
for product in tee poster; do
  cargo run --quiet --locked -- "$product" --cover tests/cover.png \
    --artist "Tidal Hours" --album "Below the Horizon" > "custom-$product.svg"
done
```

<img src="docs/images/custom-tee.svg" width="44%" alt="Tidal Hours tee with a sunset over teal waves"> <img src="docs/images/custom-poster.svg" width="44%" alt="Matching Below the Horizon poster">

Supply all three options once, in any order. Files are limited to 8 MiB and 4096 pixels on each axis. Format is detected from the contents. Files must end at the PNG or JPEG end marker. For best results export a still image with rotation already applied.

Each SVG embeds fresh PNG pixels. You can move it anywhere and open it offline. The full cover fits inside a centered square without stretching or cropping. Unused space shows the product color. Long captions use an ellipsis after 20 artist or 32 album characters, keeping combined characters together. The SVG title retains both full names.

Errors go to stderr with no SVG on stdout. Shell redirection can still create or truncate a file when a command fails.

## Continue development

- [Handoff and roadmap](docs/HANDOFF.md) covers the next PR and acceptance criteria.
- [Architecture](docs/ARCHITECTURE.md) explains the artwork and Spotify boundaries.
- [Agent guide](AGENTS.md) covers workflow, tests, and project rules.
- [Original Angular and ASP.NET project](https://github.com/ColePoulos1/SpotiBuy/tree/5d40bf99fe78c0060580e4f5bc35144592f7f5ca) remains in this repository's history.
