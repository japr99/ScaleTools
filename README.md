# ScaleTools — Cálculo de Escalas

Calculadora de escalas en **Rust**: convierte entre porcentajes y tamaños
(ancho × alto, en mm). GUI **Slint** (versión 1.1), portada de la app Python
original `ScaleSize.py` (PyQt6).

**JAPR 2027 - Version 1.1**

| Plataforma | Estado |
|---|---|
| macOS | Universal (Apple Silicon + Intel) — `.app` firmada ad-hoc + DMG |
| Windows | Mismo código; se compila en el PC con `build.ps1` (ver `COMPILAR_WINDOWS.md`) |
| Android | v1.1 en la carpeta `android/` (el APK va al release, no al repo) |

## Funcionalidad

- **Tamaño Original**: ancho y alto en mm.
- **Tipo de escala**:
  - **Porcentaje** → introduce un % y obtén el nuevo ancho × alto.
  - **Tamaño** → introduce el tamaño deseado y obtén los porcentajes con
    desglose (`70.71% x 74.07%` y debajo `70.71% = 148.49 x 210.01`…).
    Si dejas un campo vacío, se rellena proporcionalmente.
- Botón **Calcular** o tecla **Intro/Return** en cualquier parte de la ventana.
- Tema claro/oscuro según la apariencia del sistema.

## Compilar

```sh
./build_app.sh   # binario universal + ScaleTools.app firmado ad-hoc
./crear_dmg.sh   # dist/ScaleTools-<version>.dmg (la versión sale de Cargo.toml)
```

Windows: ver `COMPILAR_WINDOWS.md` (PowerShell + `build.ps1`).

## Licencia

MIT — ver el fichero [`LICENSE`](LICENSE).

## Tests

```sh
cargo test -p scale_core   # lógica pura de cálculo
```

## Estructura

| Archivo | Descripción |
|---|---|
| `src/lib.rs` | Interfaz Slint: conecta la UI con la lógica |
| `src/main.rs` | Punto de entrada (binario `ScaleTools`) |
| `ui/app.slint` | Diseño de la GUI (ventana 400×540, monocromo) |
| `scale_core/` | Lógica de cálculo pura + tests |
| `build_app.sh` | Compila aarch64 + x86_64, `lipo`, bundle `.app`, firma |
| `crear_dmg.sh` | DMG con `hdiutil`, nombre versionado |
| `build.rs` + `scale.ico` | Icono incrustado en el `.exe` de Windows |
| `build.ps1` | Compilación en Windows (PowerShell) |
| `COMPILAR_WINDOWS.md` | Guía de compilación para el PC (Windows) |
| `scale.icns` | Icono de la app macOS |