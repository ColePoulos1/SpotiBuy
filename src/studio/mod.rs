//! Composite the same trusted print used by Design mode onto local studio plates.
use crate::{Color, Design, Product};
use image::{ImageEncoder, RgbImage, codecs::png::PngEncoder};
use resvg::{tiny_skia, usvg};

const SIZE: u32 = 1400;

impl Design {
    /// Produce a self-contained studio shot, with no host font or network dependency.
    pub fn render_png(&self, product: Product, color: Color) -> Vec<u8> {
        let plate: &[u8] = match product {
            Product::Tee => include_bytes!("tee.jpg"),
            Product::Poster => include_bytes!("poster.jpg"),
            Product::Cassette => include_bytes!("cassette.jpg"),
            Product::Vinyl => include_bytes!("vinyl.jpg"),
        };
        let mut photo = image::load_from_memory(plate).unwrap().into_rgb8();
        let print = self.studio_print(product, color);
        composite(&mut photo, &print, product, color);

        let mut bytes = Vec::new();
        PngEncoder::new(&mut bytes)
            .write_image(&photo, SIZE, SIZE, image::ExtendedColorType::Rgb8)
            .expect("fixed-size RGB buffer and in-memory output");
        bytes
    }

    fn studio_print(&self, product: Product, color: Color) -> tiny_skia::Pixmap {
        let fill = color.fill();
        // Plate coordinates are in final pixels. Leave the glass rim and contact
        // shadows exposed. The print itself occupies 500 x 640 design units.
        let (transform, paper, ink) = match product {
            Product::Tee => ("translate(430 350) scale(1.08)", String::new(), "#fff6de"),
            Product::Poster => (
                "translate(341 240) scale(1.435)",
                format!(
                    r##"<rect x="300" y="148" width="799" height="1100" fill="#f8f5ed"/>
                <path stroke="{fill}" stroke-width="3" d="M341 1170H1059"/>
                <g font-size="16" letter-spacing="3" fill="{fill}">
                  <text x="341" y="1208">SOUND ARCHIVE</text>
                  <text x="1059" y="1208" text-anchor="end">Nº 001</text>
                </g>"##
                ),
                fill,
            ),
            Product::Cassette => (
                "translate(142 329) scale(1.025)",
                format!(
                    r#"<rect x="127" y="215" width="547" height="937" fill="{fill}"/>
                <g font-size="18" letter-spacing="2">
                  <text x="143" y="1115">STEREO</text>
                  <text x="654" y="1115" text-anchor="end">C60</text>
                </g>
                <path stroke="white" d="M143 1070H654"/>"#
                ),
                "#fff6de",
            ),
            Product::Vinyl => (
                "translate(162 226) scale(1.43)",
                format!(
                    r#"<rect x="99" y="252" width="842" height="888" fill="{fill}"/>
                <path stroke="white" stroke-opacity=".23" stroke-width="3" d="M113 252V1140"/>"#
                ),
                "#fff6de",
            ),
        };
        // A square sleeve needs tighter type above and below the full-width cover.
        let (top, bottom) = if product == Product::Vinyl {
            ("translate(100 26) scale(.6)", "translate(50 115) scale(.8)")
        } else {
            ("", "")
        };
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}"
          font-family="DejaVu Sans" font-weight="700" fill="{ink}">
          {paper}<g transform="{transform}">
            <g transform="{top}">{}</g>
            <g fill="#fff4d5">{}</g>
            <g transform="{bottom}">{}</g>
          </g></svg>"##,
            self.heading, self.artwork, self.footer
        );
        let mut options = usvg::Options::default();
        options.image_href_resolver.resolve_string = Box::new(|_, _| None);
        options
            .fontdb_mut()
            .load_font_data(include_bytes!("DejaVuSans-Bold.ttf").to_vec());
        let tree = usvg::Tree::from_str(&svg, &options).expect("internal print template");
        let mut layer = tiny_skia::Pixmap::new(SIZE, SIZE).unwrap();
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut layer.as_mut());
        layer
    }
}

fn composite(photo: &mut RgbImage, print: &tiny_skia::Pixmap, product: Product, color: Color) {
    // Tint darker cotton or clear plastic without tinting the white sweep.
    let dye = match color {
        Color::Ink => [0., 0., 0.12],
        Color::Forest => [-0.32, 0.57, 0.30],
        Color::Wine => [0.9, -0.25, 0.05],
    };
    for ((x, y, base), rgba) in photo.enumerate_pixels_mut().zip(print.pixels()) {
        let light = base[1] as f32;
        let alpha = rgba.alpha() as f32 / 255.;
        let tint = match product {
            Product::Tee => light.min(60.) * ((185. - light) / 100.).clamp(0., 1.),
            Product::Vinyl if x > 940 => light.min(90.) * ((175. - light) / 65.).clamp(0., 1.),
            Product::Cassette if (739..1290).contains(&x) && (223..1140).contains(&y) => {
                light.min(255. - light) * 0.68
            }
            _ => 0.,
        };
        if alpha == 0. && tint == 0. {
            // Match the studio sweep to the white margin around each shot.
            if light >= 250. {
                base.0 = [255; 3];
            }
            continue;
        }
        // The ink inherits local folds on cotton and the paper's reflected light
        // on hard surfaces. A diagonal highlight runs across the plastic case.
        let (exposure, glare) = match product {
            Product::Tee => (0.94 + (light - 42.) * 0.004, 0.),
            Product::Poster => (light / 255., 0.),
            Product::Vinyl => (light / 235., 5.),
            Product::Cassette => {
                let distance = (x as f32 + y as f32 * 0.45 - 495.).abs();
                (light / 245., 6. + 23. * (1. - distance / 200.).max(0.))
            }
        };
        // tiny-skia supplies premultiplied channels.
        let rgb = [rgba.red(), rgba.green(), rgba.blue()];
        for c in 0..3 {
            let substrate = base[c] as f32 + dye[c] * tint;
            base[c] = (substrate * (1. - alpha) + rgb[c] as f32 * exposure + glare * alpha) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgb};
    use std::io::Cursor;

    #[test]
    fn custom_cover_reaches_every_surface_without_stretching_or_tinting() {
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageRgb8(RgbImage::from_pixel(80, 20, Rgb([245, 20, 15])))
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        let design = Design::from_cover(bytes.get_ref(), "<Artist>", "A & B").unwrap();
        for (product, x, y) in [
            (Product::Tee, 700, 704),
            (Product::Poster, 700, 711),
            (Product::Cassette, 398, 665),
            (Product::Vinyl, 499, 687),
        ] {
            let png = design.render_png(product, Color::Forest);
            let photo = image::load_from_memory(&png).unwrap().into_rgb8();
            assert_eq!(photo.dimensions(), (SIZE, SIZE));
            let red = |y| {
                let [r, g, b] = photo.get_pixel(x, y).0;
                r > 175 && g < 65 && b < 65
            };
            assert!(red(y), "{product:?} should show the cover");
            assert!(!red(y + 135), "{product:?} should preserve aspect ratio");
        }
    }
}
