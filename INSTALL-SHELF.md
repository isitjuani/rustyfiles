# Installation and usage (Windows)

## Install
1. Download `rustyfiles.exe` from [Releases](https://github.com/isitjuani/rustyfiles/releases/latest).
2. Run it. The file is not signed, so Windows may warn you. Choose **More info** > **Run anyway** only if you trust the source.
3. Switch to the **Grid > Tiles** view to see the shelves.

If the app offers to update itself, be aware that an update from the original project may replace this fork.

## Use
| Action | How |
|---|---|
| Rearrange | **Edit**, then drag items onto any shelf. **Done** to finish |
| Send to Recycle Bin | **Edit**, then the ✕ on the item |
| Move into a folder | Outside Edit mode, drag onto the folder |
| Hide or show names | **Show Names** |
| Change the wood | **Shelf Design**, then pick a PNG, JPG or WebP (545×192 px recommended) |
| Go back to the default wood | **Reset Shelf** |

Extra designs: download `shelf-designs.zip` from Releases and unzip it.

Manual arrangements are saved per folder and per sort order, in `%APPDATA%\estante`.

## Build from source
    winget install --id Git.Git -e
    winget install Rustlang.Rustup
    winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

Open a new PowerShell window:

    git clone -b estantes https://github.com/isitjuani/rustyfiles
    cd rustyfiles
    cargo run --release -p rf-app
