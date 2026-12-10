//! ScaleTools — punto de entrada de escritorio.

// Evita que se abra una ventana de terminal al arrancar la app en Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    if let Err(e) = scale_tools::run_ui() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}