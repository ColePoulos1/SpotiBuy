use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageError, ImageFormat, ImageReader, Limits};
use std::io::Cursor;

pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_SIDE: u32 = 4096;

/// Return only freshly encoded pixels, discarding source metadata and file structure.
pub fn encode(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_BYTES {
        return Err("cover exceeds the 8 MiB file limit".into());
    }

    // Decoders can recover pixels from truncated files without reading the end marker.
    let format = match image::guess_format(bytes) {
        Ok(ImageFormat::Png) if bytes.ends_with(b"\0\0\0\0IEND\xaeB\x60\x82") => ImageFormat::Png,
        Ok(ImageFormat::Jpeg) if bytes.ends_with(b"\xff\xd9") => ImageFormat::Jpeg,
        Ok(ImageFormat::Png | ImageFormat::Jpeg) => {
            return Err("invalid or truncated PNG or JPEG".into());
        }
        _ => return Err("expected a PNG or JPEG cover".into()),
    };

    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(128 * 1024 * 1024); // 4096² pixels at 16 bits per RGBA channel
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let pixels = reader.decode().map_err(|err| match err {
        ImageError::Limits(_) => {
            format!("cover exceeds decoding limits (maximum {MAX_SIDE} × {MAX_SIDE} pixels)")
        }
        _ => format!("invalid {format:?} cover: {err}"),
    })?;

    let mut png = Cursor::new(Vec::new());
    pixels
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|err| format!("could not encode cover as PNG: {err}"))?;
    Ok(STANDARD.encode(png.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;

    fn fixture(format: ImageFormat, width: u32, height: u32) -> Vec<u8> {
        let mut data = Cursor::new(Vec::new());
        DynamicImage::new_rgb8(width, height)
            .write_to(&mut data, format)
            .unwrap();
        data.into_inner()
    }

    #[test]
    fn enforces_dimensions_for_both_formats() {
        for format in [ImageFormat::Png, ImageFormat::Jpeg] {
            for (width, height) in [(MAX_SIDE + 1, 1), (1, MAX_SIDE + 1)] {
                let err = encode(&fixture(format, width, height)).unwrap_err();
                assert!(err.contains("4096"), "{err}");
            }
        }
    }

    #[test]
    fn rejects_incomplete_images() {
        for format in [ImageFormat::Png, ImageFormat::Jpeg] {
            let mut data = fixture(format, 2, 3);
            assert!(encode(&data).is_ok());
            data.pop();
            assert!(encode(&data).is_err());
        }
    }
}
