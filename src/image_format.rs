use image::ImageFormat;
use std::io::Read;
use std::path::Path;

/// ファイルの先頭から形式を判定する。識別できない形式では拡張子を使用する。
pub fn detect(path: &Path) -> Option<ImageFormat> {
    let file = std::fs::File::open(path).ok()?;
    let mut header = Vec::with_capacity(32);
    file.take(32).read_to_end(&mut header).ok()?;
    image::guess_format(&header)
        .ok()
        .or_else(|| ImageFormat::from_path(path).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn detects_jpeg_and_png_even_when_extensions_are_wrong() {
        let image = image::DynamicImage::new_rgb8(2, 3);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rix-format-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        for (name, output, expected) in [
            ("jpeg-as-png.png", image::ImageOutputFormat::Jpeg(90), ImageFormat::Jpeg),
            ("png-as-jpeg.jpg", image::ImageOutputFormat::Png, ImageFormat::Png),
        ] {
            let mut bytes = Cursor::new(Vec::new());
            image.write_to(&mut bytes, output).unwrap();
            let path = dir.join(name);
            std::fs::write(&path, bytes.into_inner()).unwrap();
            assert_eq!(detect(&path), Some(expected));
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
