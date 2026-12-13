use std::sync::atomic::{AtomicBool, Ordering};

use objc2_app_kit::{NSWindow, NSWindowButton};
use tauri::WebviewWindow;

static VIDEO_ACTIVE: AtomicBool = AtomicBool::new(false);
static ENTERED_FOR_VIDEO: AtomicBool = AtomicBool::new(false);

pub fn set_video_fullscreen(window: &WebviewWindow, enable: bool) {
    VIDEO_ACTIVE.store(enable, Ordering::SeqCst);
    if enable {
        if !window.is_fullscreen().unwrap_or(false) {
            ENTERED_FOR_VIDEO.store(true, Ordering::SeqCst);
            let _ = window.set_fullscreen(true);
        }
    } else if ENTERED_FOR_VIDEO.swap(false, Ordering::SeqCst) {
        let _ = window.set_fullscreen(false);
    }
}

pub fn sync_video_fullscreen(window: &WebviewWindow) {
    if VIDEO_ACTIVE.load(Ordering::SeqCst) && !window.is_fullscreen().unwrap_or(false) {
        let _ = window.eval("document.exitFullscreen()");
    }
}

const TRAFFIC_LIGHTS: (f64, f64) = (20.0, 26.0);

pub fn place_traffic_lights(window: &WebviewWindow) {
    if window.is_fullscreen().unwrap_or(false) {
        return;
    }
    let Ok(handle) = window.ns_window() else {
        return;
    };
    let handle = handle as usize;
    let _ = window.run_on_main_thread(move || unsafe {
        let ns_window = &*(handle as *const NSWindow);
        inset_traffic_lights(ns_window, TRAFFIC_LIGHTS.0, TRAFFIC_LIGHTS.1);
    });
}

unsafe fn inset_traffic_lights(window: &NSWindow, x: f64, y: f64) {
    let Some(close) = window.standardWindowButton(NSWindowButton::CloseButton) else {
        return;
    };
    let Some(miniaturize) = window.standardWindowButton(NSWindowButton::MiniaturizeButton) else {
        return;
    };
    let zoom = window.standardWindowButton(NSWindowButton::ZoomButton);
    let Some(container) = close.superview().and_then(|view| view.superview()) else {
        return;
    };

    let close_rect = close.frame();
    let height = close_rect.size.height + y;
    let mut container_rect = container.frame();
    container_rect.size.height = height;
    container_rect.origin.y = window.frame().size.height - height;
    container.setFrame(container_rect);

    let spacing = miniaturize.frame().origin.x - close_rect.origin.x;
    let mut buttons = vec![close, miniaturize];
    buttons.extend(zoom);
    for (index, button) in buttons.into_iter().enumerate() {
        let mut origin = button.frame().origin;
        origin.x = x + index as f64 * spacing;
        button.setFrameOrigin(origin);
    }
}
