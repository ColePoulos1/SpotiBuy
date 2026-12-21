# SpotiBuy

Turn one album cover into a **tour tee, art print, vinyl sleeve and cassette**. Mix colors, compare designs and take the collection home as standalone SVGs. SpotiBuy runs on your computer. The store is fictional, with no payments, orders or fulfillment.

![SpotiBuy showing the four Night Transit mockups, design form, cart and optional Spotify lookup](docs/images/studio.png)

## Open the local storefront

Install [stable Rust](https://rustup.rs/) and a C compiler. The first build downloads dependencies and may need CMake for the TLS library. From the repository root, run

```sh
cargo run --locked -- shop
```

Open the printed `http://127.0.0.1:…` address on the same computer. The built-in *Last Train* collection by Night Transit works offline, as do local uploads and downloads.

1. **Pick a color.** Try Ink, Forest or Wine. Select any product to enlarge it and press Escape to return.
2. **Try your own design.** Enter an artist and album, choose a PNG or JPEG, then select **Apply design**. Try [the included landscape cover](tests/cover.png) with *Tidal Hours* and *Below the Horizon* to reproduce the screenshots below. An invalid upload leaves your last design intact.
3. **Build a set.** Use the **Add** buttons under the previews. Switch colors or apply another cover between additions. Each item keeps the design and color you saw when you added it.

<p align="center">
  <img src="docs/images/narrow.png" width="24%" alt="All four Forest mockups in the narrow layout">
  <img src="docs/images/cassette-preview.png" width="73.4%" alt="Enlarged Forest cassette with the Tidal Hours cover on its insert">
</p>

Use one tab on a trusted computer. Reloading keeps the design and cart and resets the color to Ink. Pressing Ctrl+C in the terminal ends the session and clears both.

## Download a collection

Select **Download ZIP** to save `spotibuy.zip`. The cart stays intact. You can remove individual copies and download again. It holds up to 100 entries and 128 MiB of rendered SVGs.

Each archive contains one SVG per item and a UTF-8 `manifest.json` in cart order. IDs start at 1 and stay with their items after removals. For example, adding a vinyl sleeve and a cassette in different colors gives you

```json
[
  {"file":"item-1.svg","product":"vinyl","color":"ink","design":"Night Transit — Last Train"},
  {"file":"item-2.svg","product":"cassette","color":"wine","design":"Night Transit — Last Train"}
]
```

Extract the ZIP and open any SVG in a browser. The artwork and names travel with each file. Only use artwork you have permission to reproduce.

## Render from the command line

The CLI writes an 800 × 900 SVG in Ink to standard output. Choose a fresh filename because shell redirection can truncate an existing file even if a command fails. Errors go to standard error.

| Product | Demo command | Preview |
| --- | --- | --- |
| Tour tee | `cargo run --quiet --locked -- tee > tee.svg` | [Tee SVG](docs/images/tee.svg) |
| Art print | `cargo run --quiet --locked -- poster > poster.svg` | [Poster SVG](docs/images/poster.svg) |
| Vinyl sleeve | `cargo run --quiet --locked -- vinyl > vinyl.svg` | [Vinyl SVG](docs/images/vinyl.svg) |
| Cassette | `cargo run --quiet --locked -- cassette > cassette.svg` | [Cassette SVG](docs/images/cassette.svg) |

To render a custom set in Bash, supply all three options once, in any order.

```sh
for product in tee poster vinyl cassette; do
  cargo run --quiet --locked -- "$product" --cover tests/cover.png \
    --artist "Tidal Hours" --album "Below the Horizon" > "custom-$product.svg"
done
```

### Artwork and captions

- Use a still PNG or JPEG up to 8 MiB and 4096 pixels per axis. The file must end at the format's end marker. Apply rotation before uploading.
- SpotiBuy re-encodes the pixels as PNG and fits the entire cover into a square. The surface color shows through any unused space.
- The storefront accepts up to 128 UTF-16 units per name. Visible captions shorten after 20 artist or 32 album characters, keeping combined characters together. Custom SVG titles and the manifest retain the full names.

## Look up an album on Spotify

This optional lookup needs internet access. The demo, uploads, cart, downloads and CLI work without a Spotify account or credentials.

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

4. Choose **Use this album** to apply its cover and names to all four products. You can edit the names or replace the image in the design form and select **Apply design** again. Add products to the cart and download as usual. Earlier cart items keep their original designs.

The shop looks up the album ID in the US catalog and downloads available artwork from Spotify’s image service. Looking up another record leaves your design intact. Once applied, the image is embedded in each SVG and the names appear in the ZIP manifest. Only use artwork you have permission to reproduce. Spotify access by itself does not grant reproduction rights.

If access fails, check your app and restart with the correct credentials. For a request limit, wait before retrying. You can continue designing offline.

## Project notes

[Architecture](docs/ARCHITECTURE.md) covers rendering, input validation and the local server. [Verification](docs/HANDOFF.md#verification) explains how to run the Rust and Chromium checks.
