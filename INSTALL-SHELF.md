# Instalación (Windows)

## Opción fácil
1. Entrá a la sección **Releases** de este repositorio y bajá el `.exe`.
2. Abrilo. Si Windows avisa, tocá **Más información** y **Ejecutar de todas formas** (solo si confiás en quien te lo pasó).
3. Elegí la vista de grilla **Tiles** para ver los estantes.

## Compilar desde el código
En PowerShell:

    winget install --id Git.Git -e
    winget install Rustlang.Rustup
    winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"

Cerrá PowerShell, abrilo de nuevo y reemplazá TU_USUARIO:

    git clone -b estantes https://github.com/TU_USUARIO/rustyfiles
    cd rustyfiles
    cargo run --release -p rf-app

La primera compilación tarda bastante.
