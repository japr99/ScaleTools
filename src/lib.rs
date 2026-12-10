//! # ScaleTools para macOS — GUI Slint
//!
//! Interfaz Slint (mismo diseño que la app Android, versión escritorio
//! compacta) + lógica pura en el crate `scale_core`.

slint::include_modules!();

use scale_core::{Fill, ScaleMode};

/// Conecta la UI con `scale_core` y arranca la ventana.
pub fn run_ui() -> Result<(), slint::PlatformError> {
    let ui = ScaleApp::new()?;

    let ui_weak = ui.as_weak();
    ui.on_calculate(move || {
        let Some(ui_calc) = ui_weak.upgrade() else {
            return;
        };
        let mode = if ui_calc.get_mode_index() == 1 {
            ScaleMode::Tamano
        } else {
            ScaleMode::Porcentaje
        };
        let out = scale_core::calculate(
            mode,
            ui_calc.get_orig_w().as_str(),
            ui_calc.get_orig_h().as_str(),
            ui_calc.get_percent().as_str(),
            ui_calc.get_size_w().as_str(),
            ui_calc.get_size_h().as_str(),
        );
        // Autorrelleno proporcional (campo que faltaba en modo Tamaño)
        if let Some((fill, value)) = out.fill {
            match fill {
                Fill::Width => ui_calc.set_size_w(value.into()),
                Fill::Height => ui_calc.set_size_h(value.into()),
            }
        }
        ui_calc.set_result_text(out.text.into());
        ui_calc.set_result_is_error(out.is_error);
    });

    // Depuración de diseño sin teclado:
    //   ST_DEMO=1 → rellena el ejemplo real 210×297 → 148.5×220 (sin calcular)
    //   ST_DEMO=2 → además calcula (muestra el resultado de 3 líneas)
    if let Ok(v) = std::env::var("ST_DEMO") {
        if v != "0" {
            ui.set_orig_w("210".into());
            ui.set_orig_h("297".into());
            ui.set_mode_index(1);
            ui.set_size_w("148.5".into());
            ui.set_size_h("220".into());
            if v == "2" {
                ui.invoke_calculate();
            }
        }
    }

    ui.run()
}