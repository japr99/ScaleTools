//! Preview de escritorio: la misma UI Slint para probarla sin teléfono.
//! Uso: `cargo run`

fn main() {
    if let Err(e) = scale_tools_android::run_ui() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}