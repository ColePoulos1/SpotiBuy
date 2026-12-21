//! Snapshot the shared renderer's output at add time. Later edits and removals
//! cannot change another item's bytes or filename.
use serde_json::{Value, json};
use spotibuy::{Color, Design, Product};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, result::ZipResult, write::SimpleFileOptions};

const MAX_ITEMS: usize = 100;
const MAX_SVG_BYTES: usize = 128 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Cart {
    items: Vec<Item>,
    last_id: u64,
}

struct Item {
    id: u64,
    product: Product,
    color: Color,
    design: String,
    svg: String,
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
        json!({"product": product, "color": color, "design": self.design})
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
    ) -> Result<(), &'static str> {
        if self.items.len() >= MAX_ITEMS {
            return Err("The cart holds up to 100 items. Remove an item to add another.");
        }
        let svg = design.render_in(product, color);
        if self.svg_bytes() + svg.len() > MAX_SVG_BYTES {
            return Err(
                "The cart holds up to 128 MiB of SVGs. Remove an item or try smaller artwork.",
            );
        }
        self.last_id += 1;
        self.items.push(Item {
            id: self.last_id,
            product,
            color,
            design: design.title().to_owned(),
            svg,
        });
        Ok(())
    }

    fn svg_bytes(&self) -> usize {
        self.items.iter().map(|item| item.svg.len()).sum()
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
            entry
        });
        Value::Array(entries.collect()).to_string()
    }

    pub(super) fn archive(&self) -> ZipResult<Vec<u8>> {
        // Leave room for the ZIP headers and JSON so a small final write
        // doesn't double the allocation for a large collection.
        let capacity = self.svg_bytes() + (self.items.len() + 1) * 2048;
        let mut zip = ZipWriter::new(Cursor::new(Vec::with_capacity(capacity)));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let mut manifest = Vec::new();
        for item in &self.items {
            let file = format!("item-{}.svg", item.id);
            zip.start_file(&file, options)?;
            zip.write_all(item.svg.as_bytes())?;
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
            cart.add(&design, Product::Poster, Color::Wine).unwrap();
        }
        let mut archive = ZipArchive::new(Cursor::new(cart.archive().unwrap())).unwrap();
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
    fn removing_one_item_frees_a_slot_without_reusing_its_id() {
        let mut cart = Cart::default();
        let design = Design::demo();
        for _ in 0..MAX_ITEMS {
            cart.add(&design, Product::Tee, Color::Ink).unwrap();
        }
        assert!(cart.add(&design, Product::Tee, Color::Ink).is_err());
        assert!(cart.remove(1));
        cart.add(&design, Product::Tee, Color::Ink).unwrap();
        assert!(!cart.remove(1));
        assert_eq!(cart.items.len(), MAX_ITEMS);
        assert_eq!(cart.items.last().unwrap().id, MAX_ITEMS as u64 + 1);
    }
}
