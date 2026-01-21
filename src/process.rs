use image::ImageOutputFormat;
use std::io::Cursor;
use anyhow::Result;

pub fn process_image(img_bytes: &[u8]) -> Result<Vec<u8>> {
    let img = image::load_from_memory(img_bytes)?;

    // Convert to RGB8 (dropping alpha if present, or converting palette)
    // into_rgb8() converts the DynamicImage to an ImageBuffer<Rgb<u8>, ...>
    let rgb_img = img.into_rgb8();

    let mut buffer = Cursor::new(Vec::new());
    // Quality 80 for JPEG
    rgb_img.write_to(&mut buffer, ImageOutputFormat::Jpeg(80))?;

    Ok(buffer.into_inner())
}
