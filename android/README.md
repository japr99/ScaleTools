# ScaleTools Android — calculadora de escalas (Slint)

App Android **100% nativa** en Rust con [Slint](https://slint.dev), port de la
calculadora de escalas de papel `ScaleTools` (macOS/Windows, egui).

**JAPR 2027 - Version 1.0** · solo ABI `arm64-v8a` · minSdk 24 · targetSdk 34
(34 a propósito: en Android 15+ el edge-to-edge se impone a las apps que
apuntan a 35 y la barra de estado se solapa con el contenido; con 34 el
sistema reserva las barras y la ventana empieza debajo)

## Estructura

| Ruta | Qué es |
|---|---|
| `scale_core/` | **Lógica pura** de cálculo (parseo, %, escalado proporcional, mensajes). Sin GUI ni dependencias; 12 tests. Separada del código egui de las otras apps |
| `ui/app.slint` | Interfaz Slint: 3 campos de texto por modo + 1 desplegable |
| `src/lib.rs` | GUI Slint + conexión con `scale_core`; `android_main` (NativeActivity) |
| `src/desktop.rs` | Binario de preview para probar la UI en Mac (`cargo run`) |
| `build.rs` | `slint-build`: compila `ui/app.slint` en código Rust |
| `res/mipmap-*` | Iconos de la app (generados de `scale.icns`) |
| `build_apk.sh` | Compila el APK con `cargo-apk2` |

## Compilar el APK

```sh
./build_apk.sh
```

Compila en release y deja una copia en **`ScaleTools.apk`** (raíz del
proyecto, ~7,8 MB, solo `arm64-v8a`), firmada con la keystore del proyecto.

### Instalar en el móvil

Vía USB (depuración USB activada en el teléfono):

```sh
adb install -r ScaleTools.apk
```

O copia `ScaleTools.apk` al teléfono (Drive/USB/cable) y ábrelo; Android
pedirá permitir "orígenes desconocidos" para la apps que lo abra.

### Keystore de release

`scaletools-release.keystore` (alias `scaletools`, password
`scaletools2027`, autofirmada, válida 10000 días). **Consérvala**: las
actualizaciones de la app deben firmarse con la misma clave. Está referenciada
en `Cargo.toml` → `[package.metadata.android.signing.release]`.

El perfil `debug` (sin `--release`) usa la keystore estándar
`~/.android/debug.keystore`, generada automáticamente.

### Por qué el APK pesa 7,8 MB

- `libscale_tools_android.so` (tu app + Slint, release optimizado y con
  strip) + `libc++_shared.so` (runtime C++ del NDK, imprescindible para
  Slint/skia).
- Sin `strip = "strip"` en `Cargo.toml` el `.so` de depuración pesa ~206 MB
  y el APK ~215 MB: no quitarlo.

## Probar la UI sin teléfono

```sh
cargo run          # preview de escritorio con la misma UI Slint
cargo test -p scale_core   # tests de la lógica
```

## Toolchain usada en este Mac

- Android SDK + NDK r30 (Homebrew `android-commandlinetools`, `sdkmanager`:
  platform-tools, platforms;android-35, build-tools;35.0.0, ndk;30.0.16248370)
- JDK 17 (Homebrew `openjdk@17`)
- Rust: `rustup target add aarch64-linux-android`
- `cargo install cargo-apk2`

Variables que usa `build_apk.sh`: `ANDROID_HOME`, `JAVA_HOME`,
`ANDROID_NDK_ROOT`.

## Añadir más ABI (teléfonos 32 bits)

En `Cargo.toml` → `[package.metadata.android] build_targets`, añade
`"armv7-linux-androideabi"` y ejecuta `rustup target add
armv7-linux-androideabi`.