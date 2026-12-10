# Compilar "ScaleTools" en Windows 11

Esta carpeta es multiplataforma: el mismo código compila en macOS (con
`build_app.sh`, binario universal + `.app` + `.dmg`) y en Windows (con este
procedimiento). El `.exe` resultante es autónomo: no necesita instalador ni
carpeta de instalación.

La app es una calculadora de escalas (GUI Slint): tamaño original
(ancho × alto, mm) → porcentaje, o tamaño deseado → porcentajes con
desglose. Firma: **JAPR 2027 - Version 1.1**.

## 1. Instalar Rust (una sola vez)

- Opción A: <https://rustup.rs> → descarga `rustup-init.exe` y ejecútalo.
- Opción B: `winget install Rustlang.Rustup`

Cierra y reabre la terminal después de instalar.

## 2. Copiar el proyecto

Copia esta carpeta al PC (p. ej. `C:\proyectos_rust\scale_tools`).
Debe incluir: `src/`, `ui/`, `scale_core/`, `build.rs`, `Cargo.toml`,
`Cargo.lock`, `scale.ico` (se incrusta en el exe; **no** hace falta copiar el
`.icns`) y `build.ps1`.

## 3. Compilar

Abre PowerShell en la carpeta y ejecuta:

    cargo build --release

o directamente:

    .\build.ps1

(siendo PowerShell reacio a scripts:
`powershell -ExecutionPolicy Bypass -File .\build.ps1`)

El binario queda en `target\release\ScaleTools.exe`
(`build.ps1` deja además una copia con ese nombre final en la raíz).

## 4. Ejecutar

Doble clic en el exe.

- Si Windows muestra SmartScreen ("Protege tu PC"): **Más información →
  Ejecutar igualmente**. El exe no está firmado; es normal en apps
  personales.
- La ventana se abre con tamaño 400×540, título "Escalado de medidas".
- La apariencia (claro/oscuro) sigue la configuración del sistema Windows.

## Instalador (opcional, Inno Setup 6)

Con Inno Setup 6 instalado, genera un instalador con nombre versionado:

    .\build_instalador.ps1

Compila la app (si falta), lee la versión de `Cargo.toml` y produce
`dist-installers\ScaleTools_<version>_Win_x64_Installer.exe`
(usando `installer.iss`).

## Comprobaciones rápidas en el PC

1. `cargo test -p scale_core` → los 13 tests son de lógica pura (no necesitan
   disco ni pantalla) y deben pasar todos.
2. Abrir el exe y comprobar: icono de la báscula en la barra de tareas y en
   el Explorador (viene de `scale.ico`).
3. Función principal: tamaño original `210` y `297`, modo **Tamaño** con
   `148.5` y `220` → resultado `70.71% x 74.07%` con desglose
   (`70.71% = 148.49 x 210.01`, `74.07% = 155.55 x 219.99`).
4. Modo **Porcentaje**: con un campo del tamaño original vacío, se
   autorrellena proporcionalmente.
5. Intro/Return en cualquier parte de la ventana calcula igual que el botón
   "Calcular".

## macOS (para referencia)

    ./build_app.sh   # ScaleTools.app universal (aarch64 + x86_64), firmado ad-hoc
    ./crear_dmg.sh   # dist/ScaleTools-<version>.dmg

## Actualizar Rust / limpiar

    rustup update
    cargo clean