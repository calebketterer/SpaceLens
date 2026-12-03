#![cfg_attr(target_os = "macos", allow(unexpected_cfgs))]

#[tauri::command]
pub fn scan_indicator(window: tauri::WebviewWindow, active: bool, percent: Option<u64>, png: Option<Vec<u8>>) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use objc::{class, msg_send, sel, sel_impl, runtime::Object};
        if active && png.as_ref().is_some_and(|p| p.len() > 2_000_000) { return Err("Icon too large".into()); }
        let fallback = active && png.is_none();
        window.run_on_main_thread(move || unsafe {
            let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
            if !active {
                let bytes = include_bytes!("../../src/assets/dock-icon.png");
                let data: *mut Object = msg_send![class!(NSData), dataWithBytes: bytes.as_ptr() length: bytes.len()];
                let image: *mut Object = msg_send![class!(NSImage), alloc];
                let image: *mut Object = msg_send![image, initWithData: data];
                if !image.is_null() {
                    let _: () = msg_send![app, setApplicationIconImage: image];
                    let _: () = msg_send![image, release];
                }
            } else if let Some(bytes) = png {
                let data: *mut Object = msg_send![class!(NSData), dataWithBytes: bytes.as_ptr() length: bytes.len()];
                let image: *mut Object = msg_send![class!(NSImage), alloc];
                let image: *mut Object = msg_send![image, initWithData: data];
                if !image.is_null() {
                    let _: () = msg_send![app, setApplicationIconImage: image];
                    let _: () = msg_send![image, release];
                }
            }
        }).map_err(|e| e.to_string())?;
        if fallback {
            use tauri::window::{ProgressBarState, ProgressBarStatus};
            window.set_progress_bar(ProgressBarState {
                status: Some(if !active { ProgressBarStatus::None } else if percent.is_some() { ProgressBarStatus::Normal } else { ProgressBarStatus::Indeterminate }),
                progress: percent,
            }).map_err(|e| e.to_string())?;
        }
    }
    #[cfg(target_os = "windows")]
    {
        let bytes = if active { png.as_deref() } else { Some(include_bytes!("../../src/assets/windows-icon.png").as_slice()) };
        if let Some(bytes) = bytes {
            if bytes.len() > 2_000_000 { return Err("Icon too large".into()); }
            let icon = tauri::image::Image::from_bytes(bytes).map_err(|e| e.to_string())?;
            window.set_icon(icon).map_err(|e| e.to_string())?;
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        use tauri::window::{ProgressBarState, ProgressBarStatus};
        let _ = png;
        window.set_progress_bar(ProgressBarState {
            status: Some(if !active { ProgressBarStatus::None } else if percent.is_some() { ProgressBarStatus::Normal } else { ProgressBarStatus::Indeterminate }),
            progress: percent.map(|p| p.min(99)),
        }).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn initialize_icon() {
    use objc::{class, msg_send, sel, sel_impl, runtime::Object};
    unsafe {
        let bytes = include_bytes!("../../src/assets/dock-icon.png");
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let data: *mut Object = msg_send![class!(NSData), dataWithBytes: bytes.as_ptr() length: bytes.len()];
        let image: *mut Object = msg_send![class!(NSImage), alloc];
        let image: *mut Object = msg_send![image, initWithData: data];
        if !image.is_null() {
            let _: () = msg_send![app, setApplicationIconImage: image];
            let _: () = msg_send![image, release];
        }
    }
}
