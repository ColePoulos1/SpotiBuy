//! Offline, deterministic merchandise mockups for fictional releases.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Tee,
    Poster,
}

mod cover;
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
        };
        Surface {
            label,
            shape,
            transform,
        }
    }
}

/// A ready-to-print design. Only trusted templates can create SVG markup.
pub struct Design {
    custom_title: Option<String>,
    print: String,
}

impl Design {
    pub fn demo() -> Self {
        Self {
            custom_title: None,
            print: r##"  <text y="50" font-size="56" font-weight="900" textLength="500" lengthAdjust="spacingAndGlyphs">NIGHT TRANSIT</text>
  <svg y="78" width="500" height="500" viewBox="0 0 500 500" overflow="hidden">
    <rect width="500" height="500" fill="#7662cf"/>
    <circle cx="315" cy="213" r="164" fill="#ff754e"/>
    <circle cx="315" cy="213" r="108" fill="#ffbc73"/>
    <circle cx="315" cy="213" r="54"/>
    <path fill="#20212b" d="M0 194L208 331 500 255V500H0Z"/>
    <path fill="#ff754e" d="M214 331L0 456V500H97Z M230 331L500 480V500H364Z"/>
    <path d="M222 338L205 500H245Z"/>
  </svg>
  <text y="626" font-size="24" letter-spacing="4">LAST TRAIN</text>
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
        let print = format!(
            r#"  {heading}
  <image y="78" width="500" height="500" preserveAspectRatio="xMidYMid meet" href="data:image/png;base64,{png}"/>
  {footer}"#
        );
        Ok(Self {
            custom_title: Some(title),
            print,
        })
    }

    /// Plain text for adapters. Escape it at the output boundary.
    pub fn title(&self) -> &str {
        self.custom_title
            .as_deref()
            .unwrap_or("Night Transit — Last Train")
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
        let print = &self.print;
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 900" role="img">
<title>{title} — {label}</title>
<rect width="800" height="900" fill="#ddd8ce"/>
{shape}
<g transform="{transform}" font-family="sans-serif" fill="#fff4d5">
{print}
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

    #[test]
    fn color_changes_only_the_surface() {
        for design in [
            Design::demo(),
            Design::from_cover(include_bytes!("../tests/cover.png"), "A", "B").unwrap(),
        ] {
            for product in [Product::Tee, Product::Poster] {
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
        for product in [Product::Tee, Product::Poster] {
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
        let tee = render_demo(Product::Tee);
        let poster = render_demo(Product::Poster);
        assert_ne!(tee, poster);
        for svg in [tee, poster] {
            assert!(svg.contains("NIGHT TRANSIT"));
            assert!(svg.contains("LAST TRAIN"));
            assert!(!svg.contains("href="));
        }
    }
}
