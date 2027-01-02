//! Options, manual order and designs of Delicious Shelf (%APPDATA%\delicious-shelf).
use gpui::{Image, ImageFormat};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, Mutex};

static NAMES: AtomicBool = AtomicBool::new(true);
static EDIT: AtomicBool = AtomicBool::new(false);
static GEN: AtomicUsize = AtomicUsize::new(0);
type Lists = HashMap<(&'static str, String), Vec<String>>;
static CACHE: LazyLock<Mutex<Lists>> = LazyLock::new(Default::default);

static DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let base = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
    let dir = base.join("delicious-shelf");
    let first_time = !dir.exists();
    let _ = std::fs::create_dir_all(&dir);
    if first_time {
        copy_old_data(&base.join("estante"), &dir);
    }
    dir
});
/// The first releases used other names for the folder and its files. The old folder is left as it was.
fn copy_old_data(old: &std::path::Path, dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(old) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let new = match name.as_str() {
            "orden" => "order".to_string(),
            "cortes" => "breaks".to_string(),
            _ => name.replacen("diseno", "design", 1),
        };
        let _ = std::fs::copy(e.path(), dir.join(new));
    }
}
fn file(name: &str) -> PathBuf { DIR.join(name) }
pub fn names() -> bool { NAMES.load(Relaxed) }
pub fn toggle_names() { NAMES.fetch_xor(true, Relaxed); }
pub fn editing() -> bool { EDIT.load(Relaxed) }
pub fn toggle_edit() { EDIT.fetch_xor(true, Relaxed); }
pub fn generation() -> usize { GEN.load(Relaxed) }

// kind: "order" (the manual order), "breaks" (the names that start a new shelf), "zoom" or "height".
pub fn list(kind: &'static str, dir: &str) -> Vec<String> {
    CACHE.lock().unwrap().entry((kind, dir.to_string())).or_insert_with(|| {
        let all = std::fs::read_to_string(file(kind)).unwrap_or_default();
        let line = all.lines().find_map(|l| l.strip_prefix(dir)?.strip_prefix('|'));
        line.map(|l| l.split('|').map(String::from).collect()).unwrap_or_default()
    }).clone()
}
pub fn save(kind: &'static str, dir: &str, names: Vec<String>) {
    let all = std::fs::read_to_string(file(kind)).unwrap_or_default();
    let prefix = format!("{dir}|");
    let mut lines: Vec<String> = all.lines().filter(|l| !l.starts_with(&prefix)).map(String::from).collect();
    if !names.is_empty() {
        lines.push(prefix + &names.join("|"));
    }
    let _ = std::fs::write(file(kind), lines.join("\n"));
    CACHE.lock().unwrap().insert((kind, dir.to_string()), names);
    GEN.fetch_add(1, Relaxed);
}

/// Empty shelves before `name`, when a shelf starts there. Format: "empty/name".
pub fn gap(cuts: &[String], name: &str) -> Option<usize> {
    cuts.iter().find_map(|c| {
        let (g, n) = c.split_once('/')?;
        (n == name).then(|| g.parse().unwrap_or(0))
    })
}
static TARGET: Mutex<Option<PathBuf>> = Mutex::new(None);
/// The folder the open menu acts on.
pub fn set_target(dir: Option<PathBuf>, zoom: u8) {
    *TARGET.lock().unwrap() = dir;
    ZOOM.store(zoom as usize, Relaxed);
}
static ZOOM: AtomicUsize = AtomicUsize::new(0);
/// Checked while every folder shows the same design at the same size.
pub fn is_default() -> bool { file("universal").exists() }
pub fn toggle_default() {
    if is_default() {
        let _ = std::fs::remove_file(file("universal"));
        return;
    }
    make_default();
    let _ = std::fs::remove_file(file("zoom"));
    let height = height_for(target().as_deref());
    let _ = std::fs::remove_file(file("height"));
    CACHE.lock().unwrap().retain(|k, _| k.0 != "zoom" && k.0 != "height");
    save("zoom", "*", vec![ZOOM.load(Relaxed).to_string()]);
    save("height", "*", vec![height.to_string()]);
    let _ = std::fs::write(file("universal"), "");
}
fn zoom_key(dir: &std::path::Path) -> String { dir.to_string_lossy().to_lowercase() }
/// The folder's own size, else the one for all folders. None: rustyfiles decides, as always.
pub fn zoom_for(dir: Option<&std::path::Path>) -> Option<u8> {
    let own = list("zoom", &zoom_key(dir?));
    let used = if own.is_empty() { list("zoom", "*") } else { own };
    used.first()?.parse().ok()
}
/// The heights of a shelf: the name in the menu, and how high it is next to the lowest one. The whole picture grows with it, so the
/// wood keeps its shape.
pub const HEIGHTS: [(&str, f32); 3] = [("Low", 1.), ("Medium", 1.14), ("Tall", 1.28)];
/// The folder's own height, else the one for all folders, else the medium one.
pub fn height_for(dir: Option<&std::path::Path>) -> usize {
    let own = dir.map(|d| list("height", &zoom_key(d))).unwrap_or_default();
    let used = if own.is_empty() { list("height", "*") } else { own };
    used.first().and_then(|n| n.parse().ok()).filter(|n| *n < HEIGHTS.len()).unwrap_or(1)
}
pub fn current_height() -> usize { height_for(target().as_deref()) }
pub fn set_height(n: usize) {
    if n != current_height() {
        save("height", &target().map_or("*".to_string(), |d| zoom_key(&d)), vec![n.to_string()]);
        let _ = std::fs::remove_file(file("universal"));
    }
}
/// The user changed the size in this folder.
pub fn zoomed(dir: Option<&std::path::Path>, size: u8) {
    let Some(d) = dir else { return };
    if zoom_for(dir).is_some_and(|old| old != size) {
        save("zoom", &zoom_key(d), vec![size.to_string()]);
        let _ = std::fs::remove_file(file("universal"));
    }
}
fn target() -> Option<PathBuf> { TARGET.lock().unwrap().clone() }
/// Where a folder keeps a design of its own (FNV-1a of its path, so the name stays the same between builds).
fn own(dir: Option<&std::path::Path>) -> Option<PathBuf> {
    let hash = dir?.to_string_lossy().to_lowercase().bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3));
    Some(file(&format!("design-{hash:016x}.png")))
}
/// The folder's own design, else the default one.
fn design_for(dir: Option<&std::path::Path>) -> PathBuf {
    own(dir).filter(|p| p.exists()).unwrap_or_else(|| file("design.png"))
}
pub fn custom_design() -> bool { design_for(target().as_deref()).exists() }

/// The designs that come with the app, by name. The first one is the default. To add one, put an image of 545×192, or of
/// the same shape, in `designs/` and a line here.
const PRESETS: [(&str, &[u8]); 10] = [
    ("Pine", include_bytes!("../assets/shelf.png")),
    ("Birch", include_bytes!("../../../designs/Birch.jpeg")),
    ("Cherry", include_bytes!("../../../designs/Cherry.jpeg")),
    ("Hickory", include_bytes!("../../../designs/Hickory.jpeg")),
    ("Mahogany", include_bytes!("../../../designs/Mahogany.jpeg")),
    ("Poplar", include_bytes!("../../../designs/Poplar.jpeg")),
    ("Red Oak", include_bytes!("../../../designs/Red Oak.jpeg")),
    ("Soft Maple", include_bytes!("../../../designs/Soft Maple.jpeg")),
    ("Walnut", include_bytes!("../../../designs/Walnut.jpeg")),
    ("Walnut Too", include_bytes!("../../../designs/Walnut too.jpeg")),
];
/// A design file holds an image of the user's, or this and the name of a preset.
const PRESET: &str = "preset:";
/// The preset a design file stands for. None: an image of the user's.
fn preset_in(bytes: &[u8]) -> Option<usize> {
    match bytes.strip_prefix(PRESET.as_bytes()) {
        // (a preset that a later version took out: the default one)
        Some(name) => Some(PRESETS.iter().position(|p| p.0.as_bytes() == name).unwrap_or(0)),
        // (picked by hand from the designs folder, before the presets were in the menu)
        None => PRESETS.iter().position(|p| p.1 == bytes),
    }
}
/// The design of `dir`: its preset, or None for an image of the user's.
fn preset_of(dir: Option<&std::path::Path>) -> Option<usize> {
    std::fs::read(design_for(dir)).map_or(Some(0), |bytes| preset_in(&bytes))
}
/// The preset of the folder the menu acts on.
pub fn current_preset() -> Option<usize> { preset_of(target().as_deref()) }
/// The presets for the menu: each name with a small picture.
pub fn presets() -> &'static [(&'static str, Arc<Image>)] {
    static SMALL: LazyLock<Vec<(&'static str, Arc<Image>)>> = LazyLock::new(|| {
        PRESETS.iter().filter_map(|(name, bytes)| {
            let one = image::load_from_memory(bytes).ok()?;
            let one = if one.width() == WIDTH * 12 { one.crop_imm(0, 0, WIDTH, HEIGHT) } else { one };
            let one = one.resize_exact(182, 64, image::imageops::FilterType::Triangle);
            Some((*name, Arc::new(Image::from_bytes(ImageFormat::Png, png(&one.to_rgba8())?))))
        }).collect()
    });
    &SMALL
}
/// What Edit mode says about the design in use.
pub fn design_label(dir: Option<&std::path::Path>) -> String {
    match preset_of(dir) {
        Some(i) => format!("Shelf design: {}", PRESETS[i].0),
        None => format!("Shelf image: {}", design_for(dir).display()),
    }
}
/// The size of a shelf's image.
pub const WIDTH: u32 = 545;
pub const HEIGHT: u32 = 192;
static NOTE: Mutex<Option<String>> = Mutex::new(None);
/// Why the last image was not taken.
pub fn note() -> Option<String> { NOTE.lock().unwrap().clone() }

fn write_design(bytes: &[u8]) {
    let default = std::fs::read(file("design.png")).ok();
    if default.as_deref().map_or(Some(0), preset_in) != preset_in(bytes) || (preset_in(bytes).is_none() && default.as_deref() != Some(bytes)) {
        let _ = std::fs::remove_file(file("universal"));
    }
    let _ = std::fs::write(own(target().as_deref()).unwrap_or_else(|| file("design.png")), bytes);
    *NOTE.lock().unwrap() = None;
    IMAGES.lock().unwrap().clear();
}
pub fn set_preset(i: usize) { write_design(format!("{PRESET}{}", PRESETS[i].0).as_bytes()); }
/// Takes an image of the user's, if it has the size of a shelf. If not, the menu opens again and says why.
pub fn set_image(path: &std::path::Path) {
    let problem = match std::fs::read(path).ok().and_then(|bytes| Some((image::load_from_memory(&bytes).ok()?, bytes))) {
        Some((img, bytes)) if (img.width(), img.height()) == (WIDTH, HEIGHT) => return write_design(&bytes),
        Some((img, _)) => format!("That image is {}×{}. It has to be {WIDTH}×{HEIGHT}.", img.width(), img.height()),
        None => "That file could not be read as an image.".to_string(),
    };
    *NOTE.lock().unwrap() = Some(problem);
    MENU.store(true, Relaxed);
    DESIGNS.store(true, Relaxed);
}
/// Takes the folder's design away: back to the default one, or to the built-in one.
pub fn reset_design() {
    let _ = std::fs::remove_file(design_for(target().as_deref()));
    IMAGES.lock().unwrap().clear();
}
/// The folder's design becomes the one of every folder.
pub fn make_default() {
    let default = file("design.png");
    let used = design_for(target().as_deref());
    if used != default {
        let Ok(bytes) = std::fs::read(&used) else { return };
        if std::fs::write(&default, bytes).is_err() { return; }
    }
    if let Some(Ok(entries)) = default.parent().map(std::fs::read_dir) {
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().starts_with("design-") { let _ = std::fs::remove_file(e.path()); }
        }
    }
    IMAGES.lock().unwrap().clear();
}
type Images = HashMap<(PathBuf, bool), (Option<std::time::SystemTime>, Arc<Image>)>;
static IMAGES: LazyLock<Mutex<Images>> = LazyLock::new(Default::default);
/// The shelf's picture. `small`: at half its size, for the low shelves, where the whole one would shimmer.
pub fn image(dir: Option<&std::path::Path>, small: bool) -> Arc<Image> {
    let used = design_for(dir);
    let stamp = std::fs::metadata(&used).and_then(|m| m.modified()).ok();
    let mut cache = IMAGES.lock().unwrap();
    if let Some((old, img)) = cache.get(&(used.clone(), small)) {
        if *old == stamp {
            return img.clone();
        }
    }
    let bytes = match preset_of(dir) {
        Some(i) => widen(PRESETS[i].1, small),
        None => std::fs::read(&used).ok().and_then(|bytes| widen(&bytes, small)),
    };
    let bytes = bytes.unwrap_or_else(|| PRESETS[0].1.to_vec());
    let img = Arc::new(Image::from_bytes(ImageFormat::Png, bytes));
    cache.insert((used, small), (stamp, img.clone()));
    img
}
/// Repeats the pattern 12 times, mirroring every other one.
fn widen(bytes: &[u8], small: bool) -> Option<Vec<u8>> {
    use image::imageops::{flip_horizontal, replace, resize, FilterType};
    let img = image::load_from_memory(bytes).ok()?;
    // (the built-in design is wide already)
    let img = if img.width() == WIDTH * 12 { img.crop_imm(0, 0, WIDTH, HEIGHT) } else { img };
    let (w, h) = if small { (WIDTH / 2, HEIGHT / 2) } else { (WIDTH, HEIGHT) };
    let one = resize(&img.to_rgba8(), w, h, FilterType::Lanczos3);
    let mirrored = flip_horizontal(&one);
    let mut wide = image::RgbaImage::new(w * 12, h);
    for i in 0..12i64 {
        replace(&mut wide, if i % 2 == 0 { &one } else { &mirrored }, i * i64::from(w), 0);
    }
    png(&wide)
}
fn png(img: &image::RgbaImage) -> Option<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

static OFF: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(file("off").exists()));
static MENU: AtomicBool = AtomicBool::new(false);
pub fn active() -> bool { !OFF.load(Relaxed) }
pub fn toggle_active() {
    let off = !OFF.fetch_xor(true, Relaxed);
    if off {
        let _ = std::fs::write(file("off"), "");
        EDIT.store(false, Relaxed);
    } else {
        let _ = std::fs::remove_file(file("off"));
    }
    GEN.fetch_add(1, Relaxed);
}
pub fn menu_open() -> bool { MENU.load(Relaxed) }
static DESIGNS: AtomicBool = AtomicBool::new(false);
static CLOSED: Mutex<Option<std::time::Instant>> = Mutex::new(None);
pub fn designs_open() -> bool { DESIGNS.load(Relaxed) }
pub fn toggle_designs() {
    DESIGNS.fetch_xor(true, Relaxed);
    *NOTE.lock().unwrap() = None;
}
pub fn close_menu() {
    MENU.store(false, Relaxed);
    DESIGNS.store(false, Relaxed);
    *NOTE.lock().unwrap() = None;
}
/// A press outside the menu. On the menu's own button it comes just before the button's click, which must not open it again.
pub fn press_outside() {
    close_menu();
    *CLOSED.lock().unwrap() = Some(std::time::Instant::now());
}
pub fn toggle_menu() {
    let just_closed = CLOSED.lock().unwrap().take().is_some_and(|at| at.elapsed().as_millis() < 500);
    if menu_open() || just_closed { close_menu() } else { MENU.store(true, Relaxed) }
}
/// The size the menu's slider was moved to.
pub fn set_zoom(size: u8) { ZOOM.store(size as usize, Relaxed); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_makes_a_shelf_at_both_sizes() {
        for (name, bytes) in PRESETS {
            for (small, size) in [(false, (6540, 192)), (true, (3264, 96))] {
                let wide = image::load_from_memory(&widen(bytes, small).unwrap()).unwrap();
                assert_eq!((wide.width(), wide.height()), size, "{name}");
            }
        }
        assert_eq!(presets().len(), PRESETS.len());
    }

    #[test]
    fn a_design_file_tells_a_preset_from_an_image() {
        assert_eq!(preset_in(b"preset:Cherry"), Some(2));
        assert_eq!(preset_in(b"preset:No longer here"), Some(0));
        assert_eq!(preset_in(PRESETS[4].1), Some(4));
        assert_eq!(preset_in(b"some image"), None);
    }
}
