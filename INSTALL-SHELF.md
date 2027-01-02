# Installation and usage (Windows)

## Install
1. Download `rustyfiles-win-Setup.exe` from [Releases](https://github.com/isitjuani/rustyfiles/releases/latest).
2. Run it. The file is not signed, so Windows may warn you. Choose **More info** > **Run anyway** only if you trust the source.
3. Open a folder. The **Delicious Shelf** button in the ribbon turns the shelves on and off.

It replaces an installed rustyfiles. Updates come from this fork, which merges the original project daily.

## Use
| Action | How |
|---|---|
| Rearrange | **Edit**, then drag items onto any shelf. **Done** to finish |
| Send to Recycle Bin | **Edit**, then the ✕ on the item |
| Move into a folder | Outside Edit mode, drag onto the folder |
| Hide or show names | **Show Names** |
| Change the wood of a folder | **Shelf Design**, then one of the built-in designs, or **Choose Image…** for a PNG, JPG or WebP of exactly 545×192 px |
| Change the size of icons and shelves | The **Icon Size** slider in the same menu. Double-click it for the default size |
| Leave more room above the icons | **Shelf Height**: Low, Medium or Tall |
| Use one design, size and height everywhere | **Make Default for All Folders**. It clears the designs of the other folders |
| Go back to the default wood | **Shelf Design**, then **Reset Shelf** |

Manual arrangements are saved per folder and per sort order, in `%APPDATA%\delicious-shelf`.

## Build from source
    winget install --id Git.Git -e
    winget install Rustlang.Rustup
    winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

Open a new PowerShell window:

    git clone -b estantes https://github.com/isitjuani/rustyfiles
    cd rustyfiles
    cargo run --release -p rf-app
