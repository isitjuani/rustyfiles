//! Opciones, orden manual y diseños de la vista de estantes (%APPDATA%\estante).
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
static IMAGE: Mutex<Option<(Option<std::time::SystemTime>, Arc<Image>)>> = Mutex::new(None);

fn file(name: &str) -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("estante");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(name)
}
pub fn names() -> bool { NAMES.load(Relaxed) }
pub fn toggle_names() { NAMES.fetch_xor(true, Relaxed); }
pub fn editing() -> bool { EDIT.load(Relaxed) }
pub fn toggle_edit() { EDIT.fetch_xor(true, Relaxed); }
pub fn generation() -> usize { GEN.load(Relaxed) }

// kind: "orden" (orden manual) o "cortes" (nombres que empiezan estante nuevo).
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

/// Espacios vacíos antes de `name`, si ahí empieza un estante. Formato: "vacíos/nombre".
pub fn gap(cuts: &[String], name: &str) -> Option<usize> {
    cuts.iter().find_map(|c| {
        let (g, n) = c.split_once('/')?;
        (n == name).then(|| g.parse().unwrap_or(0))
    })
}
pub fn custom_design() -> bool { file("diseno.png").exists() }
/// El PNG en uso; si es el incluido, se deja una copia para usar de plantilla.
pub fn design_path() -> PathBuf {
    if custom_design() {
        return file("diseno.png");
    }
    let template = file("shelf-template.png");
    if !template.exists() {
        if let Ok(img) = image::load_from_memory(include_bytes!("../assets/shelf.png")) {
            let _ = img.crop_imm(0, 0, 545, 192).save(&template);
        }
    }
    template
}
/// Copia el PNG elegido (o vuelve al original con None).
pub fn set_design(path: Option<&std::path::Path>) {
    match path {
        Some(p) => { if let Ok(bytes) = std::fs::read(p) { let _ = std::fs::write(file("diseno.png"), bytes); } }
        None => { let _ = std::fs::remove_file(file("diseno.png")); }
    }
    *IMAGE.lock().unwrap() = None;
}
pub fn image() -> Arc<Image> {
    let stamp = std::fs::metadata(file("diseno.png")).and_then(|m| m.modified()).ok();
    let mut cache = IMAGE.lock().unwrap();
    if let Some((old, img)) = cache.as_ref() {
        if *old == stamp {
            return img.clone();
        }
    }
    let bytes = widen(&file("diseno.png")).unwrap_or_else(|| include_bytes!("../assets/shelf.png").to_vec());
    let img = Arc::new(Image::from_bytes(ImageFormat::Png, bytes));
    *cache = Some((stamp, img.clone()));
    img
}
// Repite el patrón 12 veces, espejando una de cada dos.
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
