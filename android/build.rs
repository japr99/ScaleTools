//! Compila `ui/app.slint` con slint-build y genera el código Rust para
//! `slint::include_modules!()` (variable SLINT_INCLUDE_GENERATED).

fn main() {
    slint_build::compile("ui/app.slint").unwrap();
}