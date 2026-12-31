# Delicious Shelf: context for AI assistants

Fork of gelenmedya/rustyfiles (MIT, Rust + GPUI), base commit `bf12bb7`. The Delicious Shelf applies only to Grid > Tiles.

## Map (crates/rf-app)
| File | Role |
|---|---|
| `src/shelf.rs` | Edit mode, names toggle, manual order, shelf breaks, active design |
| `src/folder_view.rs` | `shelf_backdrop`, `shelf_place`, `shelf_cuts`, `shelf_key`, tile with name and shadow |
| `src/workspace.rs` | `shelf_buttons` (both toolbars) |
| `assets/shelf.png` | Default design: 545×192 pattern, mirrored 12 times (6540×192) |
| `assets/shadow.png` | Oval shadow |

Extra designs live in `designs/`.

## Expected behavior
- Shelves fill the whole view, with any number of files.
- Edit mode: items jiggle, can be dropped on any shelf, and one spare shelf is always available.
- Names (files and folders) sit below the icon. No group headers on shelves.

## Data (`%APPDATA%\estante`)
`orden` and `cortes`: one line per folder and sort order. Breaks are `empty_shelves/name`. `diseno.png` is the chosen design.

## Caveats
- Edit mode and Show Names are not saved between sessions.
- Layouts are keyed by file name, so renaming a file loses its place.
- The plank sits at 88.5% of the image height.
- `folder_view.rs` is huge: make targeted changes.
- Build: `cargo run --release -p rf-app`. No tests cover the Delicious Shelf. See also `AGENTS.md`.
