//! Demo: gradient PNG + SVG render sizes printed to stdout.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut path = std::env::temp_dir();
    path.push("media-companion-demo.png");
    media::make_gradient_png(&path)?;
    println!("gradient: {:?}", media::thumbnail_dims(&path, 2)?);
    println!("red pixels: {}", media::count_red_pixels(&path)?);
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#ff0000"/></svg>"##;
    println!(
        "svg png bytes: {}",
        media::svg_to_png_bytes(svg, 8, 8)?.len()
    );
    Ok(())
}
