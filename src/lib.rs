//! Offline, deterministic merchandise mockups for fictional releases.

#[derive(Debug, PartialEq, Eq)]
pub enum Product {
    Tee,
    Poster,
}

/// Render one piece of the original Night Transit demo collection.
pub fn render_demo(product: Product) -> String {
    let (label, surface, print) = match product {
        Product::Tee => (
            "Tour tee",
            r##"<path fill="#20212b" d="M245 100L333 70Q400 144 467 70L555 100 735 242 630 387 564 339 578 809Q400 837 222 809L236 339 170 387 65 242Z"/>
            <path fill="none" stroke="#393945" stroke-width="9" d="M322 75Q400 166 478 75M230 790Q400 815 570 790M235 338L245 206M565 338L555 206"/>"##,
            "translate(265 230) scale(.54)",
        ),
        Product::Poster => (
            "Art print",
            r##"<rect x="120" y="66" width="560" height="768" fill="#20212b"/>"##,
            "translate(150 120)",
        ),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 900" role="img">
<title>Night Transit — {label}</title>
<rect width="800" height="900" fill="#ddd8ce"/>
{surface}
<g transform="{print}" font-family="sans-serif" fill="#fff4d5">
  <text y="50" font-size="56" font-weight="900" textLength="500" lengthAdjust="spacingAndGlyphs">NIGHT TRANSIT</text>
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
  <text x="500" y="626" text-anchor="end" font-size="24">SIDE A / 01</text>
</g>
</svg>"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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
