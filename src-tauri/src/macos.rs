
use std::sync::Mutex;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationPresentationOptions, NSWindow, NSWindowButton};
use objc2_foundation::NSRect;
use tauri::WebviewWindow;

struct SavedWindow {
    frame: NSRect,
    options: NSApplicationPresentationOptions,
}

unsafe impl Send for SavedWindow {}

static VIDEO_FULLSCREEN: Mutex<Option<SavedWindow>> = Mutex::new(None);

/// Covers the whole screen without creating a fullscreen Space, and hides the
/// menu bar and Dock completely (no reveal when the pointer reaches the top).
pub fn set_video_fullscreen(window: &WebviewWindow, enable: bool) {
    if window.is_fullscreen().unwrap_or(false) {
        return;
    }
    let Ok(handle) = window.ns_window() else {
        return;
    };
    let handle = handle as usize;
    let traffic_window = window.clone();
    let _ = window.run_on_main_thread(move || unsafe {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let ns_window = &*(handle as *const NSWindow);
        let app = NSApplication::sharedApplication(mtm);
        let mut saved = VIDEO_FULLSCREEN.lock().unwrap_or_else(|error| error.into_inner());
        if enable {
            if saved.is_some() {
                return;
            }
            let Some(screen) = ns_window.screen() else {
                return;
            };
            *saved = Some(SavedWindow {
                frame: ns_window.frame(),
                options: app.presentationOptions(),
            });
            app.setPresentationOptions(
                NSApplicationPresentationOptions::HideDock
                    | NSApplicationPresentationOptions::HideMenuBar,
            );
            set_buttons_hidden(ns_window, true);
            ns_window.setFrame_display(screen.frame(), true);
        } else if let Some(previous) = saved.take() {
            app.setPresentationOptions(previous.options);
            ns_window.setFrame_display(previous.frame, true);
            set_buttons_hidden(ns_window, false);
            drop(saved);
            place_traffic_lights(&traffic_window);
        }
    });
}

unsafe fn set_buttons_hidden(window: &NSWindow, hidden: bool) {
    for kind in [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ] {
        if let Some(button) = window.standardWindowButton(kind) {
            button.setHidden(hidden);
        }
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
