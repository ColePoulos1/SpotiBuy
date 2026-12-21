//! Offline, deterministic merchandise mockups for fictional releases.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Tee,
    Poster,
    Vinyl,
    Cassette,
}

mod cover;
mod studio;
pub use cover::MAX_BYTES;
use unicode_segmentation::UnicodeSegmentation;

/// Trusted material colors. The print itself never changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Color {
    #[default]
    Ink,
    Forest,
    Wine,
}

impl Color {
    fn fill(self) -> &'static str {
        match self {
            Self::Ink => "#20212b",
            Self::Forest => "#214c40",
            Self::Wine => "#672838",
        }
    }
}

struct Surface {
    label: &'static str,
    shape: String,
    transform: &'static str,
}

impl Product {
    fn surface(self, color: Color) -> Surface {
        let fill = color.fill();
        let (label, shape, transform) = match self {
            Product::Tee => (
                "Tour tee",
                format!(
                    r##"<path fill="{fill}" d="M245 100L333 70Q400 144 467 70L555 100 735 242 630 387 564 339 578 809Q400 837 222 809L236 339 170 387 65 242Z"/>
            <path fill="none" stroke="#393945" stroke-width="9" d="M322 75Q400 166 478 75M230 790Q400 815 570 790M235 338L245 206M565 338L555 206"/>"##
                ),
                "translate(265 230) scale(.54)",
            ),
            Product::Poster => (
                "Art print",
                format!(r##"<rect x="120" y="66" width="560" height="768" fill="{fill}"/>"##),
                "translate(150 120)",
            ),
            Product::Vinyl => (
                "Vinyl sleeve",
                vinyl_sleeve(fill),
                "translate(110 355) scale(.74)",
            ),
            Product::Cassette => ("Cassette", cassette(fill), "translate(250 81) scale(.6)"),
        };
        Surface {
            label,
            shape,
            transform,
        }
    }
}

// The square jacket covers part of the disc, leaving the label and grooves exposed.
fn vinyl_sleeve(fill: &str) -> String {
    format!(
        r##"<g fill="{fill}">
  <g transform="translate(504 308)">
    <circle r="244" fill="#14151d"/>
    <path fill="#323340" d="M0 0L-183-148A235 235 0 0 1-78-222ZM0 0L183 148A235 235 0 0 1 78 222Z"/>
    <g fill="none" stroke="#555562" stroke-width="2">
      <circle r="235"/><circle r="212"/><circle r="184"/><circle r="162"/><circle r="140"/><circle r="116"/>
    </g>
    <circle r="93" fill="#ff754e"/>
    <path fill="#ffbc73" d="M-93 0H93A93 93 0 0 1-93 0"/>
    <circle r="35" fill="none" stroke="#fff4d5" stroke-width="2"/>
    <circle r="9" fill="#ddd8ce"/>
    <text y="-50" font-family="sans-serif" font-size="26" font-weight="bold" text-anchor="middle" fill="#14151d">A</text>
  </g>
  <rect x="45" y="330" width="500" height="500"/>
  <path d="M55 330V830" stroke="#fff" opacity=".18" stroke-width="3"/>
</g>"##
    )
}

// The J-card carries the full print, clear of the cassette's reel window.
fn cassette(fill: &str) -> String {
    let reel = r##"<circle r="40" fill="#fff4d5"/>
      <circle r="27" fill="#14151d" stroke="#fff4d5" stroke-width="13" stroke-dasharray="12 16.27"/>"##;
    format!(
        r##"<g fill="{fill}">
  <rect x="228" y="57" width="344" height="523" rx="9"/>
  <rect x="235" y="64" width="330" height="509" rx="5" fill="none" stroke="#fff" opacity=".25" stroke-width="3"/>
  <g transform="translate(100 478)">
    <rect width="600" height="368" rx="25" stroke="#14151d" stroke-width="7"/>
    <rect x="30" y="28" width="540" height="227" rx="20" fill="#fff4d5"/>
    <path fill="#ff754e" d="M30 92H570V212H30Z"/>
    <path fill="#ffbc73" d="M30 178H570V212H30Z"/>
    <g fill="#14151d">
      <text x="51" y="76" font-family="sans-serif" font-size="43" font-weight="bold">A</text>
      <text x="480" y="74" font-family="sans-serif" font-size="32" font-weight="bold">C60</text>
      <path stroke="#14151d" stroke-width="4" d="M105 71H460"/>
      <rect x="96" y="96" width="408" height="112" rx="56"/>
      <path d="M95 368L117 281H483L505 368Z"/>
    </g>
    <g transform="translate(156 152)">{reel}</g>
    <g transform="translate(444 152)">{reel}</g>
    <path fill="#ddd8ce" d="M256 121H370Q358 152 370 183H256Q266 152 256 121Z"/>
    <path stroke="#14151d" stroke-width="4" d="M284 121V137M308 121V144M332 121V137"/>
    <g fill="#ddd8ce">
      <circle cx="147" cy="335" r="15"/><circle cx="453" cy="335" r="15"/>
      <circle cx="209" cy="317" r="9"/><circle cx="391" cy="317" r="9"/>
    </g>
    <g fill="#14151d">
      <circle cx="20" cy="20" r="8"/><circle cx="580" cy="20" r="8"/>
      <circle cx="20" cy="348" r="8"/><circle cx="580" cy="348" r="8"/>
    </g>
  </g>
</g>"##
    )
}

/// A ready-to-print design. Only trusted templates can create SVG markup.
#[derive(Clone)]
pub struct Design {
    custom_title: Option<String>,
    heading: String,
    artwork: std::sync::Arc<str>,
    footer: String,
}

impl Design {
    pub fn demo() -> Self {
        Self {
            custom_title: None,
            heading: r##"<text y="50" font-size="56" font-weight="900" textLength="500" lengthAdjust="spacingAndGlyphs">NIGHT TRANSIT</text>"##.into(),
            artwork: r##"<svg y="78" width="500" height="500" viewBox="0 0 500 500" overflow="hidden">
    <rect width="500" height="500" fill="#7662cf"/>
    <circle cx="315" cy="213" r="164" fill="#ff754e"/>
    <circle cx="315" cy="213" r="108" fill="#ffbc73"/>
    <circle cx="315" cy="213" r="54"/>
    <path fill="#20212b" d="M0 194L208 331 500 255V500H0Z"/>
    <path fill="#ff754e" d="M214 331L0 456V500H97Z M230 331L500 480V500H364Z"/>
    <path d="M222 338L205 500H245Z"/>
  </svg>"##.into(),
            footer: r##"<text y="626" font-size="24" letter-spacing="4">LAST TRAIN</text>
  <text x="500" y="626" text-anchor="end" font-size="24">SIDE A / 01</text>"##.into(),
        }
    }

    /// Validate and embed the artwork once, then render it on any product.
    pub fn from_cover(bytes: &[u8], artist: &str, album: &str) -> Result<Self, String> {
        let artist = artist.trim();
        let album = album.trim();
        if artist.is_empty() || album.is_empty() {
            return Err("artist and album must contain text".into());
        }
        let png = cover::encode(bytes)?;
        let title = format!("{artist} — {album}");
        let heading = caption(artist, 50, 56, 20);
        let footer = caption(album, 626, 32, 32);
        let artwork = format!(
            r#"<image y="78" width="500" height="500" preserveAspectRatio="xMidYMid meet" href="data:image/png;base64,{png}"/>"#
        );
        Ok(Self {
            custom_title: Some(title),
            heading,
            artwork: artwork.into(),
            footer,
        })
    }

    /// Plain text for adapters. Escape it at the output boundary.
    pub fn title(&self) -> &str {
        self.custom_title
            .as_deref()
            .unwrap_or("Night Transit — Last Train")
    }

    /// Retained print data counted against the cart budget.
    pub fn print_bytes(&self) -> usize {
        self.heading.len() + self.artwork.len() + self.footer.len()
    }

    pub fn render(&self, product: Product) -> String {
        self.render_in(product, Color::default())
    }

    pub fn render_in(&self, product: Product, color: Color) -> String {
        let Surface {
            label,
            shape,
            transform,
        } = product.surface(color);
        // Keep the original artist-only SVG title for the built-in print.
        let title = escape(self.custom_title.as_deref().unwrap_or("Night Transit"));
        let Self {
            heading,
            artwork,
            footer,
            ..
        } = self;
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 900" role="img">
<title>{title} — {label}</title>
<rect width="800" height="900" fill="#ddd8ce"/>
{shape}
<g transform="{transform}" font-family="sans-serif" fill="#fff4d5">
  {heading}
  {artwork}
  {footer}
</g>
</svg>"##
        )
    }
}

pub fn render_demo(product: Product) -> String {
    Design::demo().render(product)
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\u{fffe}' | '\u{ffff}' => out.push('�'),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

// Keep grapheme clusters intact and retain the complete names in <title>.
fn caption(text: &str, y: u32, size: u32, limit: usize) -> String {
    let mut clusters = text.graphemes(true);
    let mut label: String = clusters.by_ref().take(limit).collect();
    if clusters.next().is_some() {
        label.push('…');
    }
    let fit = if label.graphemes(true).count() * size as usize > 500 {
        r#" textLength="500" lengthAdjust="spacingAndGlyphs""#
    } else {
        ""
    };
    format!(
        r#"<text x="250" text-anchor="middle" y="{y}" font-size="{size}" font-weight="700"{fit}>{}</text>"#,
        escape(&label)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRODUCTS: [Product; 4] = [
        Product::Tee,
        Product::Poster,
        Product::Vinyl,
        Product::Cassette,
    ];

    #[test]
    fn color_changes_only_the_surface() {
        for design in [
            Design::demo(),
            Design::from_cover(include_bytes!("../tests/cover.png"), "A", "B").unwrap(),
        ] {
            for product in PRODUCTS {
                let default = design.render(product);
                for color in [Color::Forest, Color::Wine] {
                    assert_eq!(
                        design.render_in(product, color),
                        default.replacen("#20212b", color.fill(), 1)
                    );
                }
            }
        }
    }

    #[test]
    fn captions_preserve_clusters_and_full_accessible_title() {
        let artist = "👩‍🎤".repeat(21);
        let album = "e\u{301}".repeat(33);
        let design =
            Design::from_cover(include_bytes!("../tests/cover.png"), &artist, &album).unwrap();
        for product in PRODUCTS {
            let svg = design.render(product);
            assert!(svg.contains(&format!("<title>{artist} — {album} — ")));
            assert!(svg.contains(&format!(">{}…</text>", "👩‍🎤".repeat(20))));
            assert!(svg.contains(&format!(">{}…</text>", "e\u{301}".repeat(32))));
        }
    }

    #[test]
    fn invalid_xml_characters_are_replaced() {
        assert_eq!(escape("a\0<>&\u{ffff}"), "a &lt;&gt;&amp;�");
    }

    #[test]
    fn products_share_art_but_have_distinct_surfaces() {
        let mut shapes = std::collections::HashSet::new();
        for product in PRODUCTS {
            assert!(shapes.insert(product.surface(Color::Ink).shape));
            let svg = render_demo(product);
            assert!(svg.contains("NIGHT TRANSIT"));
            assert!(svg.contains("LAST TRAIN"));
            assert!(!svg.contains("href="));
        }
    }
}
