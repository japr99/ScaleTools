//! # scale_core — Lógica de cálculo de escalas de papel
//!
//! Núcleo puro (sin GUI, sin dependencias): parseo de campos, cálculo de
//! porcentajes y escalado proporcional. Compartido por la app Android (Slint)
//! y disponible para cualquier otro front-end.
//!
//! La semántica y los mensajes son idénticos a la app original
//! `ScaleSize.py` (PyQt6) / `ScaleTools` (egui):
//! - Modo **Porcentaje**: nuevo tamaño = (pct / 100) × original.
//! - Modo **Tamaño**: porcentajes respecto del original; si falta un campo,
//!   se rellena proporcionalmente.
//!
//! JAPR 2027 - Version 1.0

/// Modo de cálculo del combo «Tipo de escala».
#[derive(PartialEq, Eq, Clone, Copy, Debug, Default)]
pub enum ScaleMode {
    /// Introducir porcentaje → se obtiene el nuevo ancho × alto.
    #[default]
    Porcentaje,
    /// Introducir ancho/alto deseados → se obtienen los porcentajes.
    Tamano,
}

/// Campo de tamaño deseado que se autorrellenó en modo `Tamano`.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Fill {
    /// Se completó el ancho a partir del alto.
    Width,
    /// Se completó el alto a partir del ancho.
    Height,
}

/// Resultado de un cálculo: texto para mostrar + (opcional) campo a
/// autorrellenar con su valor formateado a 2 decimales.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct CalcOutcome {
    /// Texto a mostrar en el área «Resultado».
    pub text: String,
    /// Campo que la UI debe reescribir (autorrelleno proporcional).
    pub fill: Option<(Fill, String)>,
    /// `true` si `text` es un mensaje de error (la UI lo pinta más pequeño
    /// para que quepa siempre).
    pub is_error: bool,
}

/// Mensajes de error mostrados en «Resultado» (misma redacción que la app
/// original).
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum CalcError {
    OriginalInvalido,
    PorcentajeInvalido,
    DeseadoInvalido,
    OriginalCero,
}

impl CalcError {
    pub fn message(self) -> &'static str {
        match self {
            Self::OriginalInvalido => "Ingrese números válidos para el tamaño original.",
            Self::PorcentajeInvalido => "Ingrese un porcentaje válido.",
            Self::DeseadoInvalido => "Ingrese números válidos para el tamaño deseado.",
            Self::OriginalCero => "El tamaño original debe ser mayor que cero.",
        }
    }
}

/// Parsea un campo numérico: acepta «12», «12.5», « 3.75 »;
/// rechaza vacío, texto no numérico e infinitos/NaN.
pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let v = t.parse::<f64>().ok()?;
    v.is_finite().then_some(v)
}

/// Modo «Porcentaje»: nuevo tamaño = (pct / 100) × tamaño original.
pub fn calc_from_percent(orig_w: f64, orig_h: f64, pct: f64) -> (f64, f64) {
    let k = pct / 100.0;
    (k * orig_w, k * orig_h)
}

/// Resultado intermedio del modo «Tamaño».
#[derive(PartialEq, Debug)]
struct SizeResult {
    width: f64,
    height: f64,
    /// `Some(false)`: el ancho se autorrellenó; `Some(true)`: el alto.
    filled: Option<bool>,
}

/// Modo «Tamaño» (replica la lógica de ScaleSize.py):
/// - Con ambos campos → porcentajes respecto del original.
/// - Falta el ancho  → ancho  = orig_w × (alto / orig_h)  (proporcional).
/// - Falta el alto  → alto  = orig_h × (ancho / orig_w)  (proporcional).
/// - Sin campos → error.
fn calc_size_mode(
    orig_w: f64,
    orig_h: f64,
    w_in: Option<f64>,
    h_in: Option<f64>,
) -> Result<SizeResult, CalcError> {
    if orig_w <= 0.0 || orig_h <= 0.0 {
        // La app original crashearía aquí (ZeroDivisionError);
        // mostramos un mensaje amable en su lugar.
        return Err(CalcError::OriginalCero);
    }
    match (w_in, h_in) {
        (Some(w), Some(h)) => Ok(SizeResult {
            width: w,
            height: h,
            filled: None,
        }),
        (None, Some(h)) => Ok(SizeResult {
            width: orig_w * (h / orig_h),
            height: h,
            filled: Some(false),
        }),
        (Some(w), None) => Ok(SizeResult {
            width: w,
            height: orig_h * (w / orig_w),
            filled: Some(true),
        }),
        (None, None) => Err(CalcError::DeseadoInvalido),
    }
}

/// Parsea un campo de «tamaño deseado»: vacío → None; inválido → error.
fn parse_deseado(s: &str) -> Result<Option<f64>, CalcError> {
    if s.trim().is_empty() {
        Ok(None)
    } else {
        parse_num(s).map(Some).ok_or(CalcError::DeseadoInvalido)
    }
}

/// Calcula según el modo y devuelve el texto a mostrar + el campo a
/// autorrellenar (si aplica). API de alto nivel para la UI.
pub fn calculate(
    mode: ScaleMode,
    orig_w: &str,
    orig_h: &str,
    percent: &str,
    size_w: &str,
    size_h: &str,
) -> CalcOutcome {
    let fail = |e: CalcError| CalcOutcome {
        text: e.message().to_owned(),
        fill: None,
        is_error: true,
    };

    // 1) Tamaño original (obligatorio en ambos modos).
    let (ow, oh) = match (parse_num(orig_w), parse_num(orig_h)) {
        (Some(w), Some(h)) => (w, h),
        _ => return fail(CalcError::OriginalInvalido),
    };

    match mode {
        ScaleMode::Porcentaje => {
            let pct = match parse_num(percent) {
                Some(p) => p,
                None => return fail(CalcError::PorcentajeInvalido),
            };
            let (w, h) = calc_from_percent(ow, oh, pct);
            CalcOutcome {
                text: format!("{w:.2} x {h:.2} mm."),
                fill: None,
                is_error: false,
            }
        }
        ScaleMode::Tamano => {
            // Campo vacío = None; campo con texto no numérico = error.
            let w_in = match parse_deseado(size_w) {
                Ok(v) => v,
                Err(e) => return fail(e),
            };
            let h_in = match parse_deseado(size_h) {
                Ok(v) => v,
                Err(e) => return fail(e),
            };
            match calc_size_mode(ow, oh, w_in, h_in) {
                Ok(r) => {
                    // Rellenamos el campo que faltaba (como hace el original).
                    let fill = match r.filled {
                        Some(false) => Some((Fill::Width, format!("{:.2}", r.width))),
                        Some(true) => Some((Fill::Height, format!("{:.2}", r.height))),
                        None => None,
                    };
                    // Porcentajes redondeados a 2 decimales (los que se
                    // muestran); debajo, cada porcentaje aplicado al
                    // tamaño original completo (desglose).
                    let pw = (r.width / ow * 100.0 * 100.0).round() / 100.0;
                    let ph = (r.height / oh * 100.0 * 100.0).round() / 100.0;
                    let linea = format!(
                        "{pw:.2}% = {:.2} x {:.2}",
                        ow * pw / 100.0,
                        oh * pw / 100.0
                    );
                    let mut text = format!("{pw:.2}% x {ph:.2}%\n{linea}");
                    if (pw - ph).abs() > 1e-9 {
                        text.push('\n');
                        text.push_str(&format!(
                            "{ph:.2}% = {:.2} x {:.2}",
                            ow * ph / 100.0,
                            oh * ph / 100.0
                        ));
                    }
                    CalcOutcome {
                        text,
                        fill,
                        is_error: false,
                    }
                }
                Err(e) => fail(e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc(mode: ScaleMode, ow: &str, oh: &str, pct: &str, sw: &str, sh: &str) -> CalcOutcome {
        calculate(mode, ow, oh, pct, sw, sh)
    }

    #[test]
    fn parsea_numeros_validos() {
        assert_eq!(parse_num("12"), Some(12.0));
        assert_eq!(parse_num("12.5"), Some(12.5));
        assert_eq!(parse_num(" 3.75 "), Some(3.75));
        assert_eq!(parse_num("0"), Some(0.0));
        assert_eq!(parse_num("-4"), Some(-4.0));
    }

    #[test]
    fn rechaza_entradas_invalidas() {
        assert_eq!(parse_num(""), None);
        assert_eq!(parse_num("   "), None);
        assert_eq!(parse_num("abc"), None);
        assert_eq!(parse_num("1,5"), None);
        assert_eq!(parse_num("12px"), None);
        assert_eq!(parse_num("inf"), None);
        assert_eq!(parse_num("NaN"), None);
    }

    #[test]
    fn porcentaje_50_de_100x50() {
        let (w, h) = calc_from_percent(100.0, 50.0, 50.0);
        assert!((w - 50.0).abs() < 1e-9);
        assert!((h - 25.0).abs() < 1e-9);
    }

    #[test]
    fn porcentaje_150_expande() {
        let (w, h) = calc_from_percent(200.0, 100.0, 150.0);
        assert!((w - 300.0).abs() < 1e-9);
        assert!((h - 150.0).abs() < 1e-9);
    }

    #[test]
    fn app_modo_porcentaje() {
        let out = calc(ScaleMode::Porcentaje, "100", "50", "50", "", "");
        assert_eq!(out.text, "50.00 x 25.00 mm.");
        assert_eq!(out.fill, None);
    }

    #[test]
    fn app_error_original_vacio() {
        let out = calc(ScaleMode::Porcentaje, "", "", "", "", "");
        assert_eq!(out.text, "Ingrese números válidos para el tamaño original.");
        assert_eq!(out.fill, None);
    }

    #[test]
    fn app_error_porcentaje_invalido() {
        let out = calc(ScaleMode::Porcentaje, "100", "50", "xyz", "", "");
        assert_eq!(out.text, "Ingrese un porcentaje válido.");
    }

    #[test]
    fn app_modo_tamano_ambos_campos() {
        let out = calc(ScaleMode::Tamano, "200", "100", "", "100", "50");
        assert_eq!(out.text, "50.00% x 50.00%\n50.00% = 100.00 x 50.00");
        assert_eq!(out.fill, None);
    }

    #[test]
    fn app_modo_tamano_rellena_ancho() {
        // Original 200×100, alto 25 → ancho = 200 × 25/100 = 50
        let out = calc(ScaleMode::Tamano, "200", "100", "", "", "25");
        assert_eq!(out.text, "25.00% x 25.00%\n25.00% = 50.00 x 25.00");
        assert_eq!(out.fill, Some((Fill::Width, "50.00".to_owned())));
    }

    #[test]
    fn app_modo_tamano_rellena_alto() {
        // Original 200×100, ancho 50 → alto = 100 × 50/200 = 25
        let out = calc(ScaleMode::Tamano, "200", "100", "", "50", "");
        assert_eq!(out.text, "25.00% x 25.00%\n25.00% = 50.00 x 25.00");
        assert_eq!(out.fill, Some((Fill::Height, "25.00".to_owned())));
    }

    #[test]
    fn app_modo_tamano_desglose_por_porcentaje() {
        // Ejemplo real: original 210×297, deseado 148.5×220.
        let out = calc(ScaleMode::Tamano, "210", "297", "", "148.5", "220");
        assert_eq!(
            out.text,
            "70.71% x 74.07%\n70.71% = 148.49 x 210.01\n74.07% = 155.55 x 219.99"
        );
    }

    #[test]
    fn app_modo_tamano_sin_campos_es_error() {
        let out = calc(ScaleMode::Tamano, "200", "100", "", "", "");
        assert_eq!(out.text, "Ingrese números válidos para el tamaño deseado.");
    }

    #[test]
    fn app_modo_tamano_original_cero_es_error() {
        let out = calc(ScaleMode::Tamano, "0", "100", "", "50", "25");
        assert_eq!(out.text, "El tamaño original debe ser mayor que cero.");
        let out = calc(ScaleMode::Tamano, "200", "0", "", "50", "25");
        assert_eq!(out.text, "El tamaño original debe ser mayor que cero.");
    }
}