//! A folder as rustyfiles draws it itself (the outline its lists show while Windows' pictures load) with the picture of something
//! in it, instead of Windows' yellow one: Settings › "Folders in rustyfiles' own style".

use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use rf_core::entry::attrs;

use crate::thumbs::{Bgra, Kind, fit_to, get_image, has_provider, has_unique_icon, is_common_picture};

/// The outline, `size` pixels wide and high, with what is in `folder` inside it. Blocking.
pub fn picture(folder: &Path, size: u32) -> anyhow::Result<Bgra> {
    // Lucide's "folder" (ISC) in the colour of `theme::kind_color`: the same as in the interface. (Thinner on a big tile, where two
    // units of 24 are a thick frame.)
    let stroke = if size < 40 { 2.0 } else { 1.5 };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#F2B33D" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"##
    );
    let mut out = crate::look::decode::svg(svg.as_bytes(), size)?.frames.swap_remove(0).0;
    // the room inside: 14 x 10 of the drawing's 24 units, around (12, 13)
    let (w, h) = (size * 14 / 24, size * 10 / 24);
    if let Some(b) = inside(folder).and_then(|file| get_image(&file, w, Kind::Thumbnail).ok())
        && b.width > 0
        && b.height > 0
    {
        let side = if b.width > b.height { w.min(h * b.width / b.height) } else { h };
        let b = fit_to(b, side.max(1));
        put(&mut out, &b, (size / 2).saturating_sub(b.width / 2), (size * 13 / 24).saturating_sub(b.height / 2));
    }
    Ok(out)
}

/// The file whose picture says most about the folder: the first with a picture of its own, else a program or a shortcut, else any.
fn inside(folder: &Path) -> Option<PathBuf> {
    // (a file that is only online would be downloaded for its picture)
    const LEFT_OUT: u32 = attrs::HIDDEN | attrs::SYSTEM | attrs::OFFLINE | attrs::RECALL_ON_OPEN | attrs::RECALL_ON_DATA_ACCESS;
    // shortcut: the first 1000 items, read them all if a folder with a picture further down is ever missed
    let items = std::fs::read_dir(folder).ok()?.flatten().take(1000);
    let files = items.filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.file_attributes() & LEFT_OUT == 0)).map(|e| e.path());
    files.min_by_key(|path| {
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if is_common_picture(path) {
            0
        } else if has_unique_icon(&ext) {
            // (asked before the provider: Windows has one for shortcuts too, and it gives their icon)
            1
        } else if has_provider(&ext) {
            0
        } else {
            2
        }
    })
}

/// `b` over `out` (both straight alpha), its top left corner at `x`, `y`; what would stand out is left out.
fn put(out: &mut Bgra, b: &Bgra, x: u32, y: u32) {
    for row in 0..b.height.min(out.height.saturating_sub(y)) {
        for col in 0..b.width.min(out.width.saturating_sub(x)) {
            let (from, to) = (((row * b.width + col) * 4) as usize, (((y + row) * out.width + x + col) * 4) as usize);
            let (new, old) = (&b.data[from..from + 4], &mut out.data[to..to + 4]);
            let (a, under) = (new[3] as u32, old[3] as u32 * (255 - new[3] as u32) / 255);
            for k in 0..3 {
                old[k] = ((new[k] as u32 * a + old[k] as u32 * under) / (a + under).max(1)) as u8;
            }
            old[3] = (a + under) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rf-own-folder-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_folder_shows_the_picture_in_it_inside_its_outline() {
        let d = folder("picture");
        let pixel = |b: &Bgra, x: u32, y: u32| <[u8; 4]>::try_from(&b.data[((y * b.width + x) * 4) as usize..][..4]).unwrap();
        for size in [16, 32, 48, 96, 256] {
            let empty = picture(&d, size).unwrap();
            assert_eq!((empty.width, empty.height), (size, size));
            assert_eq!(pixel(&empty, size / 2, size * 13 / 24)[3], 0, "nothing in an empty folder, {size} px");
            let line = pixel(&empty, size / 12, size / 2);
            assert!(line[3] > 100 && line[2] > line[1] && line[1] > line[0], "the outline's yellow at the left, {size} px: {line:?}");
        }
        std::fs::write(d.join("a.txt"), "x").unwrap();
        image::RgbImage::from_pixel(300, 200, image::Rgb([0, 0, 255])).save(d.join("z.png")).unwrap();
        for size in [16, 32, 48, 96, 256] {
            let full = picture(&d, size).unwrap();
            assert_eq!((full.width, full.height), (size, size));
            let middle = pixel(&full, size / 2, size * 13 / 24);
            assert!(middle[0] > 240 && middle[2] < 20 && middle[3] == 255, "the blue picture and not the text file, {size} px: {middle:?}");
            assert_eq!(pixel(&full, 0, 0)[3], 0);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_file_shown_is_one_with_a_picture_and_never_a_hidden_one() {
        let d = folder("choice");
        assert_eq!(inside(&d), None);
        assert_eq!(inside(&d.join("missing")), None);
        std::fs::create_dir(d.join("a folder.png")).unwrap();
        assert_eq!(inside(&d), None, "a folder in it is not a picture");
        for (name, shown) in [("b.unknown", "b.unknown"), ("a.unknown", "a.unknown"), ("c.lnk", "c.lnk"), ("y.png", "y.png"), ("x.png", "x.png")] {
            std::fs::write(d.join(name), "x").unwrap();
            assert_eq!(inside(&d), Some(d.join(shown)));
        }
        assert!(std::process::Command::new("attrib").arg("+h").arg(d.join("x.png")).status().unwrap().success());
        assert_eq!(inside(&d), Some(d.join("y.png")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
