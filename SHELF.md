# Vista de estantes: contexto para asistentes de IA

Fork de [gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles) (licencia MIT, Rust + GPUI), commit base `bf12bb7`.
Objetivo: explorador de archivos para Windows con una vista de estantería de madera. Aplica solo a Grid > Tiles.

## Dónde está cada cosa (crates/rf-app)
| Archivo | Qué hace |
|---|---|
| `src/shelf.rs` | Modo edición, mostrar nombres, orden manual, cortes de estante, diseño activo |
| `src/folder_view.rs` | `shelf_backdrop` (fondo), `shelf_place` (soltar en un estante), `shelf_cuts`, `shelf_key`, mosaico con nombre y sombra |
| `src/workspace.rs` | `shelf_buttons`: Edit/Done, Show Names, Shelf Design, Reset Shelf (en las dos barras) |
| `assets/shelf.png` | Patrón repetido y espejado (12 × 545×192) |
| `assets/shadow.png` | Sombra ovalada |

## Comportamiento esperado
- El fondo cubre toda la vista, haya 0 o miles de archivos.
- En Edit: los ítems tiemblan, ✕ envía a la papelera, se arrastra a cualquier estante y siempre hay uno libre más.
- Fuera de Edit: arrastrar y soltar como en el explorador normal.
- En estantes no se muestran encabezados de grupo.

## Datos locales (`%APPDATA%\estante`)
`orden` y `cortes`: una línea por carpeta y criterio de orden (`ruta?SortSpec|...`). Los cortes son `estantes_vacíos/nombre`.
`diseno.png`: diseño elegido. No se sube al repositorio.

## Cuidados
- `show_names` y el modo edición no se guardan entre sesiones.
- El orden y los cortes se identifican por nombre: renombrar un archivo lo saca de su lugar.
- La altura de fila depende de la imagen: la tabla está al 88,5 % del alto.
- `folder_view.rs` es enorme: hacer cambios puntuales y revisar que no afecten funciones vecinas.
- Compilar: `cargo run --release -p rf-app`. No hay pruebas propias de la vista de estantes.
- Ver también `AGENTS.md`, del proyecto original.
