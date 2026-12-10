//! ScaleTools — punto de entrada de escritorio.

fn main() {
    if let Err(e) = scale_tools::run_ui() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}