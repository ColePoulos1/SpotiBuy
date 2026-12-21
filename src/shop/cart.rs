//! Keep immutable designs so a ZIP can change formats without picking up later edits.
use crate::Format;
use serde_json::{Value, json};
use spotibuy::{Color, Design, Product};
use std::io::{self, Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

const MAX_ITEMS: usize = 100;
const MAX_CART_BYTES: usize = 128 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Cart {
    items: Vec<Item>,
    last_id: u64,
}

struct Item {
    id: u64,
    product: Product,
    color: Color,
    design: Design,
    format: Format,
}

impl Item {
    fn metadata(&self) -> Value {
        let product = match self.product {
            Product::Tee => "tee",
            Product::Poster => "poster",
            Product::Vinyl => "vinyl",
            Product::Cassette => "cassette",
        };
        let color = match self.color {
            Color::Ink => "ink",
            Color::Forest => "forest",
            Color::Wine => "wine",
        };
        json!({"product": product, "color": color, "design": self.design.title()})
    }
}

impl Cart {
    pub(super) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(super) fn add(
        &mut self,
        design: &Design,
        product: Product,
        color: Color,
        format: Format,
    ) -> Result<(), &'static str> {
        if self.items.len() >= MAX_ITEMS {
            return Err("The cart holds up to 100 items. Remove an item to add another.");
        }
        // Count each copy, even though clones share the underlying print.
        let stored: usize = self
            .items
            .iter()
            .map(|item| item.design.print_bytes())
            .sum();
        if stored + design.print_bytes() > MAX_CART_BYTES {
            return Err(
                "The cart holds up to 128 MiB of artwork. Remove an item or try smaller artwork.",
            );
        }
        self.last_id += 1;
        self.items.push(Item {
            id: self.last_id,
            product,
            color,
            design: design.clone(),
            format,
        });
        Ok(())
    }

    pub(super) fn remove(&mut self, id: u64) -> bool {
        let Some(index) = self.items.iter().position(|item| item.id == id) else {
            return false;
        };
        self.items.remove(index);
        true
    }

    pub(super) fn json(&self) -> String {
        let entries = self.items.iter().map(|item| {
            let mut entry = item.metadata();
            entry["id"] = json!(item.id);
            entry["format"] = json!(item.format.extension());
            entry
        });
        Value::Array(entries.collect()).to_string()
    }

    pub(super) fn archive(&self, override_format: Option<Format>) -> io::Result<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        // Limit the rendered files separately. A tiny print can produce a large PNG.
        let mut remaining = MAX_CART_BYTES;
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let mut manifest = Vec::new();
        for item in &self.items {
            let format = override_format.unwrap_or(item.format);
            let bytes = format.render(&item.design, item.product, item.color);
            remaining = remaining
                .checked_sub(bytes.len())
                .ok_or(io::ErrorKind::FileTooLarge)?;
            let file = format!("item-{}.{}", item.id, format.extension());
            zip.start_file(&file, options)?;
            zip.write_all(&bytes)?;
            let mut entry = item.metadata();
            entry["file"] = json!(file);
            manifest.push(entry);
        }
        zip.start_file("manifest.json", options)?;
        zip.write_all(Value::Array(manifest).to_string().as_bytes())?;
        Ok(zip.finish()?.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use zip::ZipArchive;

    #[test]
    fn duplicates_have_distinct_files_and_untrusted_titles_stay_in_metadata() {
        let design = Design::from_cover(
            include_bytes!("../../tests/cover.png"),
            r#"../"artist"\CON"#,
            "<script> & Ω",
        )
        .unwrap();
        let mut cart = Cart::default();
        for _ in 0..2 {
            cart.add(&design, Product::Poster, Color::Wine, Format::Svg)
                .unwrap();
        }
        let mut archive = ZipArchive::new(Cursor::new(cart.archive(None).unwrap())).unwrap();
        assert_eq!(archive.len(), 3);
        let manifest: Vec<Value> =
            serde_json::from_reader(archive.by_name("manifest.json").unwrap()).unwrap();
        assert_eq!(manifest.len(), 2);
        for (entry, file) in manifest.iter().zip(["item-1.svg", "item-2.svg"]) {
            assert_eq!(
                *entry,
                json!({"file": file, "product": "poster", "color": "wine", "design": design.title()})
            );
            let mut svg = String::new();
            archive
                .by_name(file)
                .unwrap()
                .read_to_string(&mut svg)
                .unwrap();
            assert_eq!(svg, design.render_in(Product::Poster, Color::Wine));
            assert!(!svg.contains("<script>"));
        }
    }

    #[test]
    fn converting_an_export_keeps_the_saved_format_and_artwork() {
        let mut cart = Cart::default();
        let design = Design::demo();
        cart.add(&design, Product::Tee, Color::Forest, Format::Png)
            .unwrap();
        cart.add(&design, Product::Vinyl, Color::Wine, Format::Svg)
            .unwrap();
        let bytes = cart.archive(Some(Format::Svg)).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut svg = String::new();
        archive
            .by_name("item-1.svg")
            .unwrap()
            .read_to_string(&mut svg)
            .unwrap();
        assert_eq!(svg, design.render_in(Product::Tee, Color::Forest));
        let saved: Value = serde_json::from_str(&cart.json()).unwrap();
        assert_eq!(saved[0]["format"], "png");

        let bytes = cart.archive(None).unwrap();
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let manifest: Value =
            serde_json::from_reader(archive.by_name("manifest.json").unwrap()).unwrap();
        assert_eq!(manifest[0]["file"], "item-1.png");
        assert_eq!(manifest[1]["file"], "item-2.svg");
        let mut png = Vec::new();
        archive
            .by_name("item-1.png")
            .unwrap()
            .read_to_end(&mut png)
            .unwrap();
        assert!(png == design.render_png(Product::Tee, Color::Forest));
    }

    #[test]
    fn removing_one_item_frees_a_slot_without_reusing_its_id() {
        let mut cart = Cart::default();
        let design = Design::demo();
        for _ in 0..MAX_ITEMS {
            cart.add(&design, Product::Tee, Color::Ink, Format::Svg)
                .unwrap();
        }
        assert!(
            cart.add(&design, Product::Tee, Color::Ink, Format::Svg)
                .is_err()
        );
        assert!(cart.remove(1));
        cart.add(&design, Product::Tee, Color::Ink, Format::Svg)
            .unwrap();
        assert!(!cart.remove(1));
        assert_eq!(cart.items.len(), MAX_ITEMS);
        assert_eq!(cart.items.last().unwrap().id, MAX_ITEMS as u64 + 1);
    }
}
