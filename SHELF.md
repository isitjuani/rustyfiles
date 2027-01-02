# Delicious Shelf: context for AI assistants

Fork of gelenmedya/rustyfiles (MIT, Rust + GPUI). Delicious Shelf is drawn on Grid > Tiles and switches to it by itself. `.github/workflows/delicious.yml` merges upstream daily and publishes a release.

## Map (crates/rf-app)
| File | Role |
|---|---|
| `src/shelf.rs` | Edit mode, names toggle, manual order, shelf breaks, active design |
| `src/folder_view.rs` | `shelf_backdrop`, `shelf_place`, `shelf_cuts`, `shelf_key`, tile with name and shadow |
| `src/workspace.rs` | `shelf_buttons` (both toolbars) |
| `assets/shelf.png` | Default design: 545×192 pattern, mirrored 12 times (6540×192) |
| `assets/shadow.png` | Oval shadow |

The other built-in designs are in `designs/` and listed in `PRESETS` (`src/shelf.rs`). To add one, put a 545×192 image there and a line in the list.

## Expected behavior
- Shelves fill the whole view, with any number of files.
- Edit mode: items jiggle, can be dropped on any shelf, and one spare shelf is always available.
- Names (files and folders) sit below the icon. No group headers on shelves.

## Data (`%APPDATA%\delicious-shelf`)
`order` and `breaks`: one line per folder and sort order. Breaks are `empty_shelves/name`. `design.png` is the default design, `design-<hash>.png` the one of a single folder, `zoom` the icon sizes and `height` the shelf heights. A design file is an image, or the text `preset:<name>`.

## Caveats
- Edit mode and Show Names are not saved between sessions.
- Layouts are keyed by file name, so renaming a file loses its place.
- The plank sits at 88.5% of the image height.
- `folder_view.rs` is huge: make targeted changes.
- Build: `cargo run --release -p rf-app`. Few tests cover it (`cargo test -p rf-app shelf::`). See also `AGENTS.md`.
