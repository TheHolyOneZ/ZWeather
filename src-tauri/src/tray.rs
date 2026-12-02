use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use std::sync::atomic::AtomicU64;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Rect, WebviewWindow,
    WebviewWindowBuilder, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};
use crate::error::Result;

pub const TRAY_ID: &str = "main-tray";

const POPOVER_W: f64 = 360.0;
const POPOVER_H: f64 = 380.0;
const POPOVER_MARGIN: f64 = 8.0;

const BLUR_REOPEN_GUARD: Duration = Duration::from_millis(300);

#[derive(Default)]
pub struct PopoverState {
    last_blur_hide: Mutex<Option<Instant>>,
    anchor: Mutex<Option<Bounds>>,
    size: Mutex<Option<(f64, f64)>>,
    #[cfg(windows)]
    session: AtomicU64,
    creating_main: AtomicBool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn mark_blur_hide(app: &AppHandle) {
    if let Some(state) = app.try_state::<PopoverState>() {
        *state.last_blur_hide.lock().unwrap() = Some(Instant::now());
    }
}

pub fn setup_tray(app: &AppHandle) -> Result<()> {
    app.manage(PopoverState::default());

    let open_i = MenuItem::with_id(app, "open", "Open Dashboard", true, None::<&str>)?;
    let quit_i  = MenuItem::with_id(app, "quit",  "Quit ZWeather", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_i, &quit_i])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("ZWeather")
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                position,
                ..
            } = event
            {
                toggle_tray_popover(tray.app_handle(), rect, position);
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    if let Some(pop) = app.get_webview_window("tray") {
        let pop_clone = pop.clone();
        let app_clone = app.clone();
        pop.on_window_event(move |event| {
            if let WindowEvent::Focused(false) = event {
                if pop_clone.is_visible().unwrap_or(false) {
                    mark_blur_hide(&app_clone);
                    hide_popover(&pop_clone);
                }
            }
        });
    }

    Ok(())
}

fn toggle_tray_popover(app: &AppHandle, tray_rect: Rect, cursor: PhysicalPosition<f64>) {
    let Some(win) = app.get_webview_window("tray") else { return };

    if win.is_visible().unwrap_or(false) {
        hide_popover(&win);
        return;
    }

    if let Some(state) = app.try_state::<PopoverState>() {
        if let Some(at) = state.last_blur_hide.lock().unwrap().take() {
            if at.elapsed() < BLUR_REOPEN_GUARD {
                return;
            }
        }
    }

    let anchor = tray_anchor(&win, tray_rect, cursor);
    if let Some(state) = app.try_state::<PopoverState>() {
        *state.anchor.lock().unwrap() = anchor;
    }
    place_popover(app, &win);
    let _ = win.show();
    let _ = win.set_focus();
    let _ = win.emit_to("tray", "zw://tray-visibility", true);

    #[cfg(windows)]
    watch_click_away(app, &win);
}

#[cfg(windows)]
mod foreground {
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut core::ffi::c_void;
    }

    pub fn is_foreground(win: &tauri::WebviewWindow) -> bool {
        let Ok(hwnd) = win.hwnd() else { return false };
        unsafe { GetForegroundWindow() as usize == hwnd.0 as usize }
    }
}

#[cfg(windows)]
fn watch_click_away(app: &AppHandle, win: &WebviewWindow) {
    let Some(state) = app.try_state::<PopoverState>() else { return };
    let session = state.session.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    let win = win.clone();

    std::thread::spawn(move || {
        let started = Instant::now();
        let mut was_foreground = false;
        let mut refocused = false;
        loop {
            std::thread::sleep(Duration::from_millis(80));
            let Some(state) = app.try_state::<PopoverState>() else { return };
            if state.session.load(Ordering::SeqCst) != session {
                return;
            }
            if !win.is_visible().unwrap_or(false) {
                return;
            }
            if foreground::is_foreground(&win) {
                was_foreground = true;
            } else if was_foreground {
                mark_blur_hide(&app);
                hide_popover(&win);
                return;
            } else if !refocused && started.elapsed() > Duration::from_millis(250) {
                refocused = true;
                let _ = win.set_focus();
            }
        }
    });
}

pub fn hide_popover(win: &WebviewWindow) {
    let _ = win.hide();
    let _ = win.emit_to("tray", "zw://tray-visibility", false);
}

fn tray_anchor(
    win: &WebviewWindow,
    tray_rect: Rect,
    cursor: PhysicalPosition<f64>,
) -> Option<Bounds> {
    let scale = win.primary_monitor().ok().flatten()?.scale_factor();
    let pos = tray_rect.position.to_physical::<f64>(scale);
    let size = tray_rect.size.to_physical::<f64>(scale);

    if size.width < 1.0 || size.height < 1.0 {
        return Some(Bounds {
            left: cursor.x,
            top: cursor.y,
            right: cursor.x + 1.0,
            bottom: cursor.y + 1.0,
        });
    }
    Some(Bounds {
        left: pos.x,
        top: pos.y,
        right: pos.x + size.width,
        bottom: pos.y + size.height,
    })
}

fn popover_frame(
    tray: Bounds,
    work: Bounds,
    monitor_mid_y: f64,
    width: f64,
    height: f64,
    margin: f64,
) -> Frame {
    let width = width.min(work.right - work.left - 2.0 * margin);
    let height = height.min(work.bottom - work.top - 2.0 * margin);
    let anchor_x = (tray.left + tray.right) / 2.0;
    let anchor_y = (tray.top + tray.bottom) / 2.0;

    let x = (anchor_x - width / 2.0)
        .min(work.right - width - margin)
        .max(work.left + margin);

    let y = if anchor_y >= monitor_mid_y {
        tray.top.min(work.bottom) - height - margin
    } else {
        tray.bottom.max(work.top) + margin
    };
    let y = y.min(work.bottom - height - margin).max(work.top + margin);

    Frame {
        x,
        y,
        width,
        height,
    }
}

fn popover_size(width: f64, height: f64, scale: f64) -> Option<(f64, f64)> {
    if ![width, height, scale]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
    {
        return None;
    }
    Some((
        (width / scale).max(POPOVER_W),
        (height / scale).max(POPOVER_H),
    ))
}

fn place_popover(app: &AppHandle, win: &WebviewWindow) {
    let Some(state) = app.try_state::<PopoverState>() else {
        return;
    };
    let Some(tray) = *state.anchor.lock().unwrap() else {
        return;
    };
    let (width, height) = state.size.lock().unwrap().unwrap_or((POPOVER_W, POPOVER_H));

    let Some(monitor) = app
        .monitor_from_point(
            (tray.left + tray.right) / 2.0,
            (tray.top + tray.bottom) / 2.0,
        )
        .ok()
        .flatten()
        .or_else(|| win.primary_monitor().ok().flatten())
    else {
        return;
    };
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    let work = Bounds {
        left: area.position.x as f64,
        top: area.position.y as f64,
        right: area.position.x as f64 + area.size.width as f64,
        bottom: area.position.y as f64 + area.size.height as f64,
    };
    let mid_y = monitor.position().y as f64 + monitor.size().height as f64 / 2.0;

    let frame = popover_frame(
        tray,
        work,
        mid_y,
        width * scale,
        height * scale,
        POPOVER_MARGIN * scale,
    );
    let size = PhysicalSize::new(frame.width.round() as u32, frame.height.round() as u32);

    let _ = win.set_size(size);
    let _ = win.set_position(PhysicalPosition::new(
        frame.x.round() as i32,
        frame.y.round() as i32,
    ));
    let _ = win.set_size(size);
}

pub fn fit_popover(app: &AppHandle, width: f64, height: f64) {
    let Some(win) = app.get_webview_window("tray") else {
        return;
    };
    let Some(state) = app.try_state::<PopoverState>() else {
        return;
    };
    let Some(size) = popover_size(width, height, win.scale_factor().unwrap_or(1.0)) else {
        return;
    };

    {
        let mut current = state.size.lock().unwrap();
        let (old_w, old_h) = current.unwrap_or((POPOVER_W, POPOVER_H));
        if (old_w - size.0).abs() < 0.5 && (old_h - size.1).abs() < 0.5 {
            return;
        }
        *current = Some(size);
    }

    if win.is_visible().unwrap_or(false) {
        place_popover(app, &win);
    }
}

pub fn show_main(app: &AppHandle) {
    if let Some(pop) = app.get_webview_window("tray") {
        hide_popover(&pop);
    }

    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }

    let Some(state) = app.try_state::<PopoverState>() else { return };
    if state.creating_main.swap(true, Ordering::SeqCst) {
        return;
    }

    let app = app.clone();
    std::thread::spawn(move || {
        create_main(&app);
        if let Some(state) = app.try_state::<PopoverState>() {
            state.creating_main.store(false, Ordering::SeqCst);
        }
    });
}

fn create_main(app: &AppHandle) {
    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .cloned()
    else {
        return;
    };

    let built = WebviewWindowBuilder::from_config(app, &config)
        .map(|b| b.initialization_script("window.__ZW_REOPENED__ = true;"))
        .and_then(|b| b.build());

    match built {
        Ok(win) => init_main_window(&win),
        Err(e) => tracing::error!("failed to recreate main window: {e}"),
    }
}

pub fn init_main_window(win: &WebviewWindow) {
    let _ = win.set_decorations(false);
    let _ = win.show();
    let _ = win.set_focus();

    #[cfg(target_os = "linux")]
    {
        if let Ok(size) = win.inner_size() {
            let _ = win.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                width: size.width + 1,
                height: size.height,
            }));
            let _ = win.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                width: size.width,
                height: size.height,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_HD_BOTTOM_TASKBAR: Bounds = Bounds {
        left: 0.0,
        top: 0.0,
        right: 1920.0,
        bottom: 1032.0,
    };
    const TRAY_BOTTOM: Bounds = Bounds {
        left: 1800.0,
        top: 1040.0,
        right: 1824.0,
        bottom: 1072.0,
    };

    #[test]
    fn taller_popover_grows_up_from_bottom_taskbar() {
        let base = popover_frame(
            TRAY_BOTTOM,
            FULL_HD_BOTTOM_TASKBAR,
            540.0,
            360.0,
            380.0,
            8.0,
        );
        let tall = popover_frame(
            TRAY_BOTTOM,
            FULL_HD_BOTTOM_TASKBAR,
            540.0,
            360.0,
            475.0,
            8.0,
        );

        assert_eq!(
            base,
            Frame {
                x: 1552.0,
                y: 644.0,
                width: 360.0,
                height: 380.0
            }
        );
        assert_eq!(
            tall,
            Frame {
                x: 1552.0,
                y: 549.0,
                width: 360.0,
                height: 475.0
            }
        );
        assert_eq!(tall.y + tall.height, 1024.0);
    }

    #[test]
    fn taller_popover_grows_down_from_top_taskbar() {
        let work = Bounds {
            left: 0.0,
            top: 48.0,
            right: 1920.0,
            bottom: 1080.0,
        };
        let tray = Bounds {
            left: 1800.0,
            top: 8.0,
            right: 1824.0,
            bottom: 40.0,
        };
        let frame = popover_frame(tray, work, 540.0, 450.0, 475.0, 8.0);

        assert_eq!(
            frame,
            Frame {
                x: 1462.0,
                y: 56.0,
                width: 450.0,
                height: 475.0
            }
        );
    }

    #[test]
    fn popover_never_leaves_the_work_area() {
        let work = Bounds {
            left: 0.0,
            top: 0.0,
            right: 1366.0,
            bottom: 728.0,
        };
        let tray = Bounds {
            left: 1300.0,
            top: 736.0,
            right: 1324.0,
            bottom: 760.0,
        };
        let frame = popover_frame(tray, work, 384.0, 360.0, 900.0, 8.0);

        assert_eq!(frame.height, 712.0);
        assert_eq!(frame.y, 8.0);
        assert!(frame.x + frame.width <= 1358.0);
    }

    #[test]
    fn popover_stays_inside_left_edge() {
        let tray = Bounds {
            left: 4.0,
            top: 1040.0,
            right: 28.0,
            bottom: 1072.0,
        };
        let frame = popover_frame(tray, FULL_HD_BOTTOM_TASKBAR, 540.0, 360.0, 380.0, 8.0);

        assert_eq!(frame.x, 8.0);
    }

    #[test]
    fn popover_size_follows_text_zoom() {
        assert_eq!(popover_size(450.0, 475.0, 1.0), Some((450.0, 475.0)));
        assert_eq!(popover_size(450.0, 475.0, 1.25), Some((360.0, 380.0)));
        assert_eq!(popover_size(563.0, 594.0, 1.25), Some((450.4, 475.2)));
    }

    #[test]
    fn popover_size_never_below_default() {
        assert_eq!(
            popover_size(200.0, 100.0, 1.0),
            Some((POPOVER_W, POPOVER_H))
        );
    }

    #[test]
    fn popover_size_rejects_bad_input() {
        assert_eq!(popover_size(0.0, 400.0, 1.0), None);
        assert_eq!(popover_size(360.0, f64::NAN, 1.0), None);
        assert_eq!(popover_size(360.0, 400.0, 0.0), None);
        assert_eq!(popover_size(f64::INFINITY, 400.0, 1.0), None);
    }
}
