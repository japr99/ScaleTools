//! # ScaleTools para macOS — GUI Slint
//!
//! Interfaz Slint (mismo diseño que la app Android, versión escritorio
//! compacta) + lógica pura en el crate `scale_core`.

slint::include_modules!();

use scale_core::{Fill, ScaleMode};

/// Traza opcional (`ST_DEBUG=1`) en un archivo del directorio temporal.
#[cfg(windows)]
fn log_line(line: &str) {
    if std::env::var_os("ST_DEBUG").is_none() {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("scaletools-center.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Rectángulo de ventana en coordenadas de pantalla (píxeles físicos).
#[cfg(windows)]
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct WinRect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// Enlaces user32 necesarios para localizar y mover la ventana.
#[cfg(windows)]
mod win32 {
    use super::WinRect;

    #[repr(C)]
    #[derive(Default)]
    pub struct MonitorInfoEx {
        pub cb_size: u32,
        pub rc_monitor: WinRect,
        pub rc_work: WinRect,
        pub dw_flags: u32,
        pub sz_device: [u16; 32],
    }

    pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
    pub const SWP_NOSIZE: u32 = 0x0001;
    pub const SWP_NOZORDER: u32 = 0x0004;
    pub const SWP_NOACTIVATE: u32 = 0x0010;

    pub type EnumWindowsProc =
        unsafe extern "system" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32;

    #[link(name = "user32")]
    extern "system" {
        pub fn EnumWindows(callback: EnumWindowsProc, lparam: *mut std::ffi::c_void) -> i32;
        pub fn GetWindowThreadProcessId(hwnd: *mut std::ffi::c_void, pid: *mut u32) -> u32;
        pub fn IsWindowVisible(hwnd: *mut std::ffi::c_void) -> i32;
        pub fn GetWindowTextLengthW(hwnd: *mut std::ffi::c_void) -> i32;
        pub fn GetWindowRect(hwnd: *mut std::ffi::c_void, rect: *mut WinRect) -> i32;
        pub fn SetWindowPos(
            hwnd: *mut std::ffi::c_void,
            insert_after: *mut std::ffi::c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        pub fn MonitorFromWindow(hwnd: *mut std::ffi::c_void, flags: u32) -> *mut std::ffi::c_void;
        pub fn GetMonitorInfoW(monitor: *mut std::ffi::c_void, info: *mut MonitorInfoEx) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetCurrentProcessId() -> u32;
    }
}

/// HWND de la ventana principal del proceso, o `None` si todavía no existe.
///
/// Se buscan las ventanas de nivel superior del proceso actual: la ventana
/// de la app es la única visible con título y de tamaño razonable (la ventana
/// interna de winit y los IME se descartan por título vacío o tamaño 0).
#[cfg(windows)]
fn app_window() -> Option<isize> {
    unsafe extern "system" fn callback(
        hwnd: *mut std::ffi::c_void,
        lparam: *mut std::ffi::c_void,
    ) -> i32 {
        let state = &mut *(lparam as *mut Option<isize>);

        let mut pid = 0u32;
        if win32::GetWindowThreadProcessId(hwnd, &mut pid) == 0
            || pid != win32::GetCurrentProcessId()
        {
            return 1;
        }
        if win32::IsWindowVisible(hwnd) == 0 || win32::GetWindowTextLengthW(hwnd) == 0 {
            return 1;
        }

        let mut rect = WinRect::default();
        if win32::GetWindowRect(hwnd, &mut rect) == 0 {
            return 1;
        }
        if rect.right - rect.left < 100 || rect.bottom - rect.top < 100 {
            return 1;
        }

        *state = Some(hwnd as isize);
        0
    }

    let mut found: Option<isize> = None;
    unsafe {
        win32::EnumWindows(callback, &mut found as *mut Option<isize> as *mut std::ffi::c_void);
    }
    found
}

/// Centra la ventana en el área de trabajo de su monitor.
///
/// Slint/winit no fija la posición y el sistema la coloca junto a la esquina.
/// Se usa el área de trabajo (excluye la barra de tareas) y el tamaño real de
/// la ventana, marco incluido, para centrarla de verdad.
#[cfg(windows)]
unsafe fn center_window(hwnd: isize) {
    let hwnd = hwnd as *mut std::ffi::c_void;

    let mut window_rect = WinRect::default();
    if win32::GetWindowRect(hwnd, &mut window_rect) == 0 {
        log_line("centrar: GetWindowRect fallo\n");
        return;
    }

    let monitor = win32::MonitorFromWindow(hwnd, win32::MONITOR_DEFAULTTONEAREST);
    if monitor.is_null() {
        log_line("centrar: sin monitor\n");
        return;
    }

    let mut info = win32::MonitorInfoEx::default();
    info.cb_size = std::mem::size_of::<win32::MonitorInfoEx>() as u32;
    if win32::GetMonitorInfoW(monitor, &mut info) == 0 {
        log_line("centrar: GetMonitorInfo fallo\n");
        return;
    }

    let width = window_rect.right - window_rect.left;
    let height = window_rect.bottom - window_rect.top;
    let work = info.rc_work;

    let x = work.left + ((work.right - work.left) - width) / 2;
    let y = work.top + ((work.bottom - work.top) - height) / 2;

    let moved = win32::SetWindowPos(
        hwnd,
        std::ptr::null_mut(),
        x,
        y,
        0,
        0,
        win32::SWP_NOSIZE | win32::SWP_NOZORDER | win32::SWP_NOACTIVATE,
    );

    log_line(&format!(
        "ventana=({},{})-({},{}) {}x{}  area=({},{})-({},{})  -> ({},{}) movido={}\n",
        window_rect.left,
        window_rect.top,
        window_rect.right,
        window_rect.bottom,
        width,
        height,
        work.left,
        work.top,
        work.right,
        work.bottom,
        x,
        y,
        moved,
    ));
}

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

    // Windows: el sistema deja la ventana junto a la esquina. Se centra en
    // cuanto el window manager la ha creado; hasta entonces el handle no
    // existe, así que se reintenta en segundo plano (no bloquea el arranque).
    #[cfg(windows)]
    std::thread::spawn(|| {
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(60));
            if let Some(hwnd) = app_window() {
                unsafe { center_window(hwnd) };
                return;
            }
        }
        log_line("centrar: no se encontro la ventana\n");
    });

    ui.run()
}