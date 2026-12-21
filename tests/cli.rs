use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, RgbImage};
use roxmltree::Document;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_spotibuy");
const ARTIST: &str = "海 & <月>";
const ALBUM: &str = r#"A "B" 'C' & 🎵"#;

#[test]
fn reproduces_demo_previews() {
    for (product, preview) in [
        ("tee", include_str!("../docs/images/tee.svg")),
        ("poster", include_str!("../docs/images/poster.svg")),
        ("vinyl", include_str!("../docs/images/vinyl.svg")),
        ("cassette", include_str!("../docs/images/cassette.svg")),
    ] {
        let result = Command::new(BIN).arg(product).output().unwrap();
        assert!(result.status.success());
        assert_eq!(
            String::from_utf8(result.stdout).unwrap(),
            preview.replace("\r\n", "\n")
        );
    }
}

#[test]
fn explicit_formats_keep_svg_text_and_emit_a_complete_png() {
    let svg = Command::new(BIN)
        .args(["tee", "--format", "svg"])
        .output()
        .unwrap();
    assert!(svg.status.success());
    assert_eq!(
        String::from_utf8(svg.stdout).unwrap(),
        include_str!("../docs/images/tee.svg").replace("\r\n", "\n")
    );

    let png = Command::new(BIN)
        .args([
            "poster",
            "--album",
            "Below the Horizon",
            "--format",
            "png",
            "--artist",
            "Tidal Hours",
            "--cover",
            "tests/cover.png",
        ])
        .output()
        .unwrap();
    assert!(
        png.status.success(),
        "{}",
        String::from_utf8_lossy(&png.stderr)
    );
    assert!(png.stdout.ends_with(b"IEND\xae\x42\x60\x82"));
    let image = image::load_from_memory_with_format(&png.stdout, ImageFormat::Png).unwrap();
    assert_eq!((image.width(), image.height()), (1400, 1400));
}

#[test]
fn rejects_bad_arguments_without_emitting_art() {
    for args in [
        vec![],
        vec!["unknown"],
        vec!["tee", "poster"],
        vec!["tee", "--format"],
        vec!["tee", "--format", "jpeg"],
        vec!["tee", "--format", "png", "--format", "svg"],
        vec!["tee", "--format", "png", "--artist", "A"],
        vec!["tee", "--cover", "tests/cover.png"],
        vec!["poster", "--artist", "A", "--album", "B", "--cover"],
        vec![
            "tee",
            "--cover",
            "tests/cover.png",
            "--artist",
            "A",
            "--album",
            "B",
            "--artist",
            "C",
        ],
    ] {
        let result = Command::new(BIN).args(args).output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains("<tee|poster|vinyl|cassette>"));
    }
}

fn test_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spotibuy-{name}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}

fn custom(product: &str, cover: &Path) -> Output {
    Command::new(BIN)
        .args([product, "--album", ALBUM, "--cover"])
        .arg(cover)
        .args(["--artist", ARTIST])
        .output()
        .unwrap()
}

#[test]
fn custom_collection_survives_moving_without_source() {
    let products = ["tee", "poster", "vinyl", "cassette"];
    let dir = test_dir("collection");
    let export = dir.join("export");
    fs::create_dir(&export).unwrap();
    for ext in ["png", "jpg"] {
        let cover = dir.join(format!("original cover.{ext}"));
        image::open("tests/cover.png")
            .unwrap()
            .save(&cover)
            .unwrap();
        let pixels = image::open(&cover).unwrap().to_rgba8();
        for product in products {
            let result = custom(product, &cover);
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let file = format!("{product}.svg");
            fs::write(dir.join(&file), result.stdout).unwrap();
            fs::rename(dir.join(&file), export.join(&file)).unwrap();
        }
        fs::remove_file(&cover).unwrap();

        for product in products {
            let svg = fs::read_to_string(export.join(format!("{product}.svg"))).unwrap();
            let doc = Document::parse(&svg).unwrap();
            assert!(
                doc.root_element()
                    .has_tag_name(("http://www.w3.org/2000/svg", "svg"))
            );
            for text in [ARTIST, ALBUM] {
                assert!(
                    doc.descendants()
                        .any(|n| n.has_tag_name("text") && n.text() == Some(text))
                );
            }
            let image = doc.descendants().find(|n| n.has_tag_name("image")).unwrap();
            assert_eq!(
                image.attribute("preserveAspectRatio"),
                Some("xMidYMid meet")
            );
            let data = image
                .attribute("href")
                .unwrap()
                .strip_prefix("data:image/png;base64,")
                .unwrap();
            let png = STANDARD.decode(data).unwrap();
            let decoded = image::load_from_memory_with_format(&png, ImageFormat::Png).unwrap();
            assert_eq!(decoded.to_rgba8(), pixels);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

fn assert_cover_error(cover: &Path) -> String {
    let result = custom("tee", cover);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains(cover.to_string_lossy().as_ref()));
    error
}

#[test]
fn rejects_missing_malformed_and_oversized_covers() {
    let dir = test_dir("errors");
    let cover = dir.join("bad.png");
    assert_cover_error(&cover);
    fs::write(&cover, b"not a PNG").unwrap();
    assert_cover_error(&cover);
    fs::write(&cover, b"<svg><script/></svg>").unwrap();
    assert_cover_error(&cover);
    for (width, height) in [(4097, 1), (1, 4097)] {
        RgbImage::new(width, height).save(&cover).unwrap();
        assert_cover_error(&cover);
    }
    fs::copy("tests/cover.png", &cover).unwrap();
    fs::File::options()
        .write(true)
        .open(&cover)
        .unwrap()
        .set_len(8 * 1024 * 1024 + 1)
        .unwrap();
    assert!(assert_cover_error(&cover).contains("8 MiB"));
    fs::remove_dir_all(dir).unwrap();
}
