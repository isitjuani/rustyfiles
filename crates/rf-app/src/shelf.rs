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

// kind: "order" (the manual order), "breaks" (the names that start a new shelf) or "zoom".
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
    CACHE.lock().unwrap().retain(|k, _| k.0 != "zoom");
    save("zoom", "*", vec![ZOOM.load(Relaxed).to_string()]);
    let _ = std::fs::write(file("universal"), "");
}
fn zoom_key(dir: &std::path::Path) -> String { dir.to_string_lossy().to_lowercase() }
/// The folder's own size, else the one for all folders. None: rustyfiles decides, as always.
pub fn zoom_for(dir: Option<&std::path::Path>) -> Option<u8> {
    let own = list("zoom", &zoom_key(dir?));
    let used = if own.is_empty() { list("zoom", "*") } else { own };
    used.first()?.parse().ok()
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
/// The PNG in use; for the built-in one, a copy is left to use as a template.
pub fn design_path(dir: Option<&std::path::Path>) -> PathBuf {
    let used = design_for(dir);
    if used.exists() {
        return used;
    }
    let template = file("shelf-template.png");
    if !template.exists() {
        if let Ok(img) = image::load_from_memory(include_bytes!("../assets/shelf.png")) {
            let _ = img.crop_imm(0, 0, 545, 192).save(&template);
        }
    }
    template
}
/// Sets the folder's design; None goes back to the default, or to the built-in one.
pub fn set_design(path: Option<&std::path::Path>) {
    let own = own(target().as_deref());
    match path {
        Some(p) => {
            if let Ok(bytes) = std::fs::read(p) {
                if std::fs::read(file("design.png")).ok().as_ref() != Some(&bytes) {
                    let _ = std::fs::remove_file(file("universal"));
                }
                let _ = std::fs::write(own.unwrap_or_else(|| file("design.png")), bytes);
            }
        }
        None => { let _ = std::fs::remove_file(design_for(target().as_deref())); }
    }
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
type Images = HashMap<PathBuf, (Option<std::time::SystemTime>, Arc<Image>)>;
static IMAGES: LazyLock<Mutex<Images>> = LazyLock::new(Default::default);
pub fn image(dir: Option<&std::path::Path>) -> Arc<Image> {
    let used = design_for(dir);
    let stamp = std::fs::metadata(&used).and_then(|m| m.modified()).ok();
    let mut cache = IMAGES.lock().unwrap();
    if let Some((old, img)) = cache.get(&used) {
        if *old == stamp {
            return img.clone();
        }
    }
    let bytes = widen(&used).unwrap_or_else(|| include_bytes!("../assets/shelf.png").to_vec());
    let img = Arc::new(Image::from_bytes(ImageFormat::Png, bytes));
    cache.insert(used, (stamp, img.clone()));
    img
}
// Repeats the pattern 12 times, mirroring every other one.
fn widen(path: &std::path::Path) -> Option<Vec<u8>> {
    use image::imageops::{flip_horizontal, replace, resize, FilterType};
    let one = resize(&image::load_from_memory(&std::fs::read(path).ok()?).ok()?.to_rgba8(), 545, 192, FilterType::Lanczos3);
    let mirrored = flip_horizontal(&one);
    let mut wide = image::RgbaImage::new(545 * 12, 192);
    for i in 0..12i64 {
        replace(&mut wide, if i % 2 == 0 { &one } else { &mirrored }, i * 545, 0);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    wide.write_to(&mut out, image::ImageFormat::Png).ok()?;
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
pub fn toggle_menu() { MENU.fetch_xor(true, Relaxed); }
