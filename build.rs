// Generates the application icon (.ico) and embeds it, together with version
// information, into the Windows executable.

#[allow(dead_code)]
mod icon {
    include!("src/icon.rs");
}

use std::io::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let ico_path = out_dir.join("app.ico");
    write_ico(&ico_path, &[16, 20, 24, 32, 40, 48, 64, 256]).expect("failed to write icon");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().unwrap());
    res.set("ProductName", "yt-dlp Simple WebM");
    res.set("FileDescription", "yt-dlp Simple WebM");
    res.set("InternalName", "yt-dlp-simple-webm");
    res.set("OriginalFilename", "yt-dlp-simple-webm.exe");
    res.set("CompanyName", "AV1-Lover");
    res.set("LegalCopyright", "The Unlicense (public domain)");
    res.set_manifest(
        r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
    </windowsSettings>
  </application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0"
        processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
</assembly>"#,
    );
    res.compile().expect("failed to compile Windows resources");
}

/// Writes a multi-resolution .ico using 32-bit BMP entries.
fn write_ico(path: &PathBuf, sizes: &[u32]) -> std::io::Result<()> {
    let mut images: Vec<Vec<u8>> = Vec::new();
    for &size in sizes {
        let rgba = icon::render_icon(size);
        let mut bmp = Vec::new();
        // BITMAPINFOHEADER (height is doubled: XOR image + AND mask)
        bmp.extend_from_slice(&40u32.to_le_bytes());
        bmp.extend_from_slice(&(size as i32).to_le_bytes());
        bmp.extend_from_slice(&((size * 2) as i32).to_le_bytes());
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&32u16.to_le_bytes());
        bmp.extend_from_slice(&0u32.to_le_bytes());
        let mask_row = (size.div_ceil(32) * 4) as usize;
        let img_size = (size * size * 4) as usize + mask_row * size as usize;
        bmp.extend_from_slice(&(img_size as u32).to_le_bytes());
        bmp.extend_from_slice(&[0u8; 16]);
        // Pixels, bottom-up BGRA
        for y in (0..size).rev() {
            for x in 0..size {
                let i = ((y * size + x) * 4) as usize;
                bmp.extend_from_slice(&[rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]]);
            }
        }
        // AND mask (all zero: alpha channel is authoritative)
        bmp.extend(std::iter::repeat_n(0u8, mask_row * size as usize));
        images.push(bmp);
    }

    let mut f = std::fs::File::create(path)?;
    f.write_all(&0u16.to_le_bytes())?;
    f.write_all(&1u16.to_le_bytes())?;
    f.write_all(&(sizes.len() as u16).to_le_bytes())?;
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&size, img) in sizes.iter().zip(&images) {
        let dim = if size >= 256 { 0u8 } else { size as u8 };
        f.write_all(&[dim, dim, 0, 0])?;
        f.write_all(&1u16.to_le_bytes())?;
        f.write_all(&32u16.to_le_bytes())?;
        f.write_all(&(img.len() as u32).to_le_bytes())?;
        f.write_all(&offset.to_le_bytes())?;
        offset += img.len() as u32;
    }
    for img in &images {
        f.write_all(img)?;
    }
    Ok(())
}
