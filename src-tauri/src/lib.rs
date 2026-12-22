use windows::Win32::Foundation::{HANDLE, POINT};
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CopyImage, GetCursorPos, LoadCursorW, SetSystemCursor, SystemParametersInfoW, HCURSOR,
    IDC_CROSS, IMAGE_CURSOR, LR_SHARED, OCR_NORMAL, SPIF_SENDCHANGE, SPI_SETCURSORS,
};

fn reset_windows_cursor() {
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE);
    }
}

#[tauri::command]
fn set_picker_cursor(active: bool) {
    unsafe {
        if active {
            if let Ok(hcursor) = LoadCursorW(None, IDC_CROSS) {
                if let Ok(copy) = CopyImage(HANDLE(hcursor.0), IMAGE_CURSOR, 0, 0, LR_SHARED) {
                    let _ = SetSystemCursor(HCURSOR(copy.0), OCR_NORMAL);
                }
            }
        } else {
            reset_windows_cursor();
        }
    }
}

#[tauri::command]
fn get_pixel_at_cursor() -> Result<(u8, u8, u8), String> {
    unsafe {
        let mut point = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut point).is_err() {
            return Err("Impossibile leggere posizione cursore".into());
        }

        let hdc = GetDC(None);
        let pixel = GetPixel(hdc, point.x, point.y);
        ReleaseDC(None, hdc);

        let color = pixel.0;
        if color == 0xFFFFFFFF {
            return Err("Pixel non valido".into());
        }

        let r = (color & 0xFF) as u8;
        let g = ((color >> 8) & 0xFF) as u8;
        let b = ((color >> 16) & 0xFF) as u8;

        Ok((r, g, b))
    }
}

#[tauri::command]
fn is_left_mouse_down() -> bool {
    unsafe { (GetAsyncKeyState(0x01) as u16 & 0x8000) != 0 }
}

#[tauri::command]
fn is_pick_cancelled() -> bool {
    unsafe {
        let esc = (GetAsyncKeyState(0x1B) as u16 & 0x8000) != 0;
        let right_click = (GetAsyncKeyState(0x02) as u16 & 0x8000) != 0;
        esc || right_click
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed = event {
                reset_windows_cursor();
            }
        })
        .invoke_handler(tauri::generate_handler![
            set_picker_cursor,
            get_pixel_at_cursor,
            is_left_mouse_down,
            is_pick_cancelled
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
