//! Write rendered sheets to disk: one PNG, a zip of PNGs, or a folder of PNGs.

use crate::render::RenderedFrame;
use std::io::{Cursor, Write};
use std::path::Path;

/// "005_Walk_3.png". Characters unsafe in file names become '_'.
pub fn file_name(action: usize, name: &str) -> String {
    let safe: String = name
        .trim()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!("{action:03}_{safe}.png")
}

pub fn png_bytes(sheet: RenderedFrame) -> Result<Vec<u8>, String> {
    let img = image::RgbaImage::from_raw(sheet.width, sheet.height, sheet.pixels)
        .ok_or_else(|| crate::strings::ERR_INVALID_BUFFER.to_string())?;
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

pub fn write_zip(path: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    // PNG is already compressed.
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in files {
        zip.start_file(name.as_str(), options).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())?;
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn write_folder(dir: &Path, files: &[(String, Vec<u8>)]) -> Result<(), String> {
    for (name, bytes) in files {
        std::fs::write(dir.join(name), bytes).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_name_is_padded_and_safe() {
        assert_eq!(file_name(5, "Walk 3"), "005_Walk_3.png");
        assert_eq!(file_name(12, "a/b\\c:d"), "012_a_b_c_d.png");
    }

    #[test]
    fn writes_png_folder_and_zip() {
        let sheet = RenderedFrame {
            width: 2,
            height: 1,
            pixels: vec![255; 8],
            anchors: Vec::new(),
            body_anchor: None,
            origin_x: 0.0,
            origin_y: 0.0,
        };
        let png = png_bytes(sheet).expect("png");
        assert!(png.starts_with(b"\x89PNG"));
        let files = vec![(file_name(0, "Idle 0"), png)];

        let dir = tempfile::tempdir().expect("tmp");
        write_folder(dir.path(), &files).expect("folder");
        assert!(dir.path().join("000_Idle_0.png").is_file());

        let zip_path = dir.path().join("out.zip");
        write_zip(&zip_path, &files).expect("zip");
        let bytes = std::fs::read(&zip_path).expect("read");
        assert!(bytes.starts_with(b"PK"));
    }
}
