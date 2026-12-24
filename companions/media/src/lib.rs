//! Executed examples behind Unit 17.7 (`image`) and 17.8 (resvg/tiny-skia).
//! Versions pinned in Cargo.toml: image 0.25, resvg 0.51, usvg 0.51,
//! tiny-skia 0.12. (Lessons 17.7/17.8 originally sketched older pins;
//! the promoted snippets use these verified APIs.)

use image::{DynamicImage, GenericImageView as _, ImageBuffer, Rgba};

/// Create a 4x2 RGBA gradient and save it as PNG (17.7 encode path).
pub fn make_gradient_png(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(4, 2);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgba([
            ((x * 40) as u8).min(255),
            ((y * 100) as u8).min(255),
            128,
            255,
        ]);
    }
    img.save(path)?;
    Ok(())
}

/// Decode, report dimensions, and thumbnail (aspect-preserved fit).
pub fn thumbnail_dims(
    path: &std::path::Path,
    max: u32,
) -> Result<(u32, u32, u32, u32), Box<dyn std::error::Error>> {
    let img = image::open(path)?;
    let (w, h) = img.dimensions();
    let thumb = img.thumbnail(max, max);
    let (tw, th) = thumb.dimensions();
    Ok((w, h, tw, th))
}

/// Count strongly-red pixels after decode (17.7 pixel access).
pub fn count_red_pixels(path: &std::path::Path) -> Result<usize, Box<dyn std::error::Error>> {
    let img: DynamicImage = image::open(path)?;
    let rgba = img.to_rgba8();
    Ok(rgba.pixels().filter(|p| p[0] > 100 && p[1] < 50).count())
}

/// Parse SVG text to a `usvg::Tree`, rasterize into a `tiny_skia::Pixmap`,
/// return PNG bytes (17.8). Raw text is never rendered directly.
pub fn svg_to_png_bytes(
    svg: &str,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("pixmap size must be non-zero")?;
    // resvg 0.51 dropped FitTo: scale lives in the Transform now.
    let size = tree.size();
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / size.width(),
        height as f32 / size.height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap.encode_png()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("media-companion-{}-{name}.png", std::process::id()));
        p
    }

    #[test]
    fn image_encode_decode_thumbnail() {
        let path = temp_path("gradient");
        make_gradient_png(&path).unwrap();
        let (w, h, tw, th) = thumbnail_dims(&path, 2).unwrap();
        assert_eq!((w, h), (4, 2));
        assert!(tw <= 2 && th <= 2 && tw >= 1 && th >= 1);
        // Row y=0: green=0, red = 0,40,80,120 -> one pixel has red>100.
        // Row y=1: green=100, filtered out by green<50. Total = 1.
        assert_eq!(count_red_pixels(&path).unwrap(), 1);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn svg_renders_to_png() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#ff0000"/></svg>"##;
        let png = svg_to_png_bytes(svg, 8, 8).unwrap();
        assert_eq!(&png[0..4], b"\x89PNG", "PNG magic bytes");
        assert!(png.len() > 8);
    }
}
