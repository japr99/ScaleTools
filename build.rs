//! Compila `ui/app.slint` con slint-build y genera el código Rust para
//! `slint::include_modules!()`. En Windows, además, incrusta `scale.ico`.

fn main() {
    slint_build::compile("ui/app.slint").unwrap();

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("scale.ico");
        if let Err(e) = res.compile() {
            // No bloquea la compilación: sin icono el exe sigue funcionando.
            println!("cargo:warning=no se pudo incrustar el icono: {e}");
        }
    }
}