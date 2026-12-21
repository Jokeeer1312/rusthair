#![windows_subsystem = "windows"]

mod config;
mod renderer;
mod win32;

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use config::{Config, CrosshairStyle, COLOR_PRESETS};
use renderer::render_crosshair;
use win32::*;

const WM_TRAYICON: UINT = WM_USER + 1;
const TRAY_ICON_ID: UINT = 1;

// IDs de atajos globales
const HK_TOGGLE: INT = 1;
const HK_NEXT_STYLE: INT = 2;
const HK_NEXT_COLOR: INT = 3;
const HK_MOVE_UP: INT = 4;
const HK_MOVE_DOWN: INT = 5;
const HK_MOVE_LEFT: INT = 6;
const HK_MOVE_RIGHT: INT = 7;
const HK_CENTER: INT = 8;
const HK_SIZE_UP: INT = 9;
const HK_SIZE_DOWN: INT = 10;
const HK_QUIT: INT = 11;

// IDs del menu contextual
const IDM_TOGGLE: usize = 1001;
const IDM_OUTLINE: usize = 1002;
const IDM_CENTER: usize = 1003;
const IDM_EDIT_CFG: usize = 1004;
const IDM_RELOAD_CFG: usize = 1005;
const IDM_EXIT: usize = 1006;

const IDM_STYLE_BASE: usize = 2000;
const IDM_COLOR_BASE: usize = 2100;
const IDM_SIZE_INC: usize = 2210;
const IDM_SIZE_DEC: usize = 2211;
const IDM_SIZE_PRESET_BASE: usize = 2220;
const SIZE_PRESETS: [i32; 9] = [3, 4, 6, 8, 10, 12, 16, 20, 24];
const IDM_THICK_BASE: usize = 2300; // 1..=4
const IDM_GAP_BASE: usize = 2400;   // 0, 2, 4, 6, 8

struct AppState {
    hwnd: HWND,
    cfg: Config,
}

impl AppState {
    fn update_overlay(&self) {
        if !self.cfg.visible {
            unsafe {
                ShowWindow(self.hwnd, SW_HIDE);
            }
            return;
        }

        let (w, h, pixels) = render_crosshair(&self.cfg);
        let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };

        let x = (screen_w - w) / 2 + self.cfg.offset_x;
        let y = (screen_h - h) / 2 + self.cfg.offset_y;

        unsafe {
            let screen_dc = GetDC(null_mut());
            if screen_dc.is_null() {
                return;
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_null() {
                ReleaseDC(null_mut(), screen_dc);
                return;
            }

            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                    biWidth: w,
                    biHeight: -h, // top-down DIB
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..Default::default()
                },
                bmiColors: [RGBQUAD::default()],
            };

            let mut bits: *mut c_void = null_mut();
            let hbmp = CreateDIBSection(screen_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !hbmp.is_null() && !bits.is_null() {
                std::ptr::copy_nonoverlapping(
                    pixels.as_ptr(),
                    bits as *mut u32,
                    pixels.len(),
                );
                let old_obj = SelectObject(mem_dc, hbmp);

                let pt_dst = POINT { x, y };
                let pt_src = POINT { x: 0, y: 0 };
                let size = SIZE { cx: w, cy: h };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA,
                };

                UpdateLayeredWindow(
                    self.hwnd,
                    screen_dc,
                    &pt_dst,
                    &size,
                    mem_dc,
                    &pt_src,
                    0,
                    &blend,
                    ULW_ALPHA,
                );

                SelectObject(mem_dc, old_obj);
                DeleteObject(hbmp);
            }

            DeleteDC(mem_dc);
            ReleaseDC(null_mut(), screen_dc);

            ShowWindow(self.hwnd, SW_SHOWNA);
            SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
    }

    fn save_and_refresh(&self) {
        self.cfg.save();
        self.update_overlay();
    }

    fn show_tray_menu(&self) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }

            let toggle_text = if self.cfg.visible {
                "Ocultar mirilla (F8)"
            } else {
                "Mostrar mirilla (F8)"
            };
            append_str(menu, MF_STRING | if self.cfg.visible { MF_CHECKED } else { MF_UNCHECKED }, IDM_TOGGLE, toggle_text);
            AppendMenuW(menu, MF_SEPARATOR, 0, null());

            // Submenu estilos
            let style_menu = CreatePopupMenu();
            for (i, st) in CrosshairStyle::ALL.iter().enumerate() {
                let flag = if *st == self.cfg.style { MF_CHECKED } else { MF_UNCHECKED };
                append_str(style_menu, MF_STRING | flag, IDM_STYLE_BASE + i, st.name());
            }
            append_str(menu, MF_POPUP, style_menu as usize, "Estilo (F9)");

            // Submenu colores
            let color_menu = CreatePopupMenu();
            for (i, (name, col)) in COLOR_PRESETS.iter().enumerate() {
                let flag = if *col == self.cfg.color { MF_CHECKED } else { MF_UNCHECKED };
                append_str(color_menu, MF_STRING | flag, IDM_COLOR_BASE + i, name);
            }
            append_str(menu, MF_POPUP, color_menu as usize, "Color (F10)");

            // Submenu tamano
            let size_menu = CreatePopupMenu();
            append_str(size_menu, MF_STRING, IDM_SIZE_INC, "Aumentar +1 px (Ctrl+Alt+RePag)");
            append_str(size_menu, MF_STRING, IDM_SIZE_DEC, "Reducir -1 px (Ctrl+Alt+AvPag)");
            AppendMenuW(size_menu, MF_SEPARATOR, 0, null());
            for (i, val) in SIZE_PRESETS.iter().enumerate() {
                let flag = if self.cfg.size == *val { MF_CHECKED } else { MF_UNCHECKED };
                let label = if self.cfg.size == *val {
                    format!("{val} px (actual)")
                } else {
                    format!("{val} px")
                };
                append_str(size_menu, MF_STRING | flag, IDM_SIZE_PRESET_BASE + i, &label);
            }
            append_str(menu, MF_POPUP, size_menu as usize, &format!("Tamano ({} px)", self.cfg.size));

            // Submenu grosor
            let thick_menu = CreatePopupMenu();
            for t in 1..=4 {
                let flag = if self.cfg.thickness == t { MF_CHECKED } else { MF_UNCHECKED };
                append_str(thick_menu, MF_STRING | flag, IDM_THICK_BASE + t as usize, &format!("{t} px"));
            }
            append_str(menu, MF_POPUP, thick_menu as usize, "Grosor");

            // Submenu gap
            let gap_menu = CreatePopupMenu();
            for (i, g) in [0, 2, 4, 6, 8].iter().enumerate() {
                let flag = if self.cfg.gap == *g { MF_CHECKED } else { MF_UNCHECKED };
                append_str(gap_menu, MF_STRING | flag, IDM_GAP_BASE + i, &format!("{g} px"));
            }
            append_str(menu, MF_POPUP, gap_menu as usize, "Hueco central (Gap)");

            let outline_flag = if self.cfg.outline { MF_CHECKED } else { MF_UNCHECKED };
            append_str(menu, MF_STRING | outline_flag, IDM_OUTLINE, "Contorno negro");

            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            append_str(menu, MF_STRING, IDM_CENTER, "Centrar (0, 0)");
            append_str(menu, MF_STRING, IDM_EDIT_CFG, "Editar crosshair.cfg");
            append_str(menu, MF_STRING, IDM_RELOAD_CFG, "Recargar config");
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            append_str(menu, MF_STRING, IDM_EXIT, "Salir");

            let mut pt = POINT::default();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, pt.x, pt.y, 0, self.hwnd, null());
            PostMessageW(self.hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
    }

    fn handle_hotkey(&mut self, id: INT) {
        match id {
            HK_TOGGLE => {
                self.cfg.visible = !self.cfg.visible;
                self.save_and_refresh();
            }
            HK_NEXT_STYLE => {
                self.cfg.style = self.cfg.style.next();
                self.save_and_refresh();
            }
            HK_NEXT_COLOR => {
                self.cfg.cycle_color();
                self.save_and_refresh();
            }
            HK_MOVE_UP => {
                self.cfg.offset_y = (self.cfg.offset_y - 1).clamp(-1000, 1000);
                self.save_and_refresh();
            }
            HK_MOVE_DOWN => {
                self.cfg.offset_y = (self.cfg.offset_y + 1).clamp(-1000, 1000);
                self.save_and_refresh();
            }
            HK_MOVE_LEFT => {
                self.cfg.offset_x = (self.cfg.offset_x - 1).clamp(-1000, 1000);
                self.save_and_refresh();
            }
            HK_MOVE_RIGHT => {
                self.cfg.offset_x = (self.cfg.offset_x + 1).clamp(-1000, 1000);
                self.save_and_refresh();
            }
            HK_CENTER => {
                self.cfg.offset_x = 0;
                self.cfg.offset_y = 0;
                self.save_and_refresh();
            }
            HK_SIZE_UP => {
                self.cfg.size = (self.cfg.size + 1).clamp(2, 60);
                self.save_and_refresh();
            }
            HK_SIZE_DOWN => {
                self.cfg.size = (self.cfg.size - 1).clamp(2, 60);
                self.save_and_refresh();
            }
            HK_QUIT => unsafe {
                DestroyWindow(self.hwnd);
            },
            _ => {}
        }
    }

    fn handle_command(&mut self, id: usize) {
        match id {
            IDM_TOGGLE => {
                self.cfg.visible = !self.cfg.visible;
                self.save_and_refresh();
            }
            IDM_OUTLINE => {
                self.cfg.outline = !self.cfg.outline;
                self.save_and_refresh();
            }
            IDM_CENTER => {
                self.cfg.offset_x = 0;
                self.cfg.offset_y = 0;
                self.save_and_refresh();
            }
            IDM_EDIT_CFG => {
                self.cfg.save();
                let path = Config::config_path();
                let path_w = to_wide_null(&path.to_string_lossy());
                let open_w = to_wide_null("open");
                unsafe {
                    ShellExecuteW(self.hwnd, open_w.as_ptr(), path_w.as_ptr(), null(), null(), SW_SHOWNORMAL);
                }
            }
            IDM_RELOAD_CFG => {
                self.cfg = Config::load();
                self.update_overlay();
            }
            IDM_EXIT => unsafe {
                DestroyWindow(self.hwnd);
            },
            IDM_SIZE_INC => {
                self.cfg.size = (self.cfg.size + 1).clamp(2, 60);
                self.save_and_refresh();
            }
            IDM_SIZE_DEC => {
                self.cfg.size = (self.cfg.size - 1).clamp(2, 60);
                self.save_and_refresh();
            }
            _ if (IDM_SIZE_PRESET_BASE..IDM_SIZE_PRESET_BASE + SIZE_PRESETS.len()).contains(&id) => {
                self.cfg.size = SIZE_PRESETS[id - IDM_SIZE_PRESET_BASE];
                self.save_and_refresh();
            }
            _ if (IDM_STYLE_BASE..IDM_STYLE_BASE + CrosshairStyle::ALL.len()).contains(&id) => {
                self.cfg.style = CrosshairStyle::ALL[id - IDM_STYLE_BASE];
                self.save_and_refresh();
            }
            _ if (IDM_COLOR_BASE..IDM_COLOR_BASE + COLOR_PRESETS.len()).contains(&id) => {
                self.cfg.color = COLOR_PRESETS[id - IDM_COLOR_BASE].1;
                self.save_and_refresh();
            }
            _ if (IDM_THICK_BASE + 1..=IDM_THICK_BASE + 4).contains(&id) => {
                self.cfg.thickness = (id - IDM_THICK_BASE) as i32;
                self.save_and_refresh();
            }
            _ if (IDM_GAP_BASE..IDM_GAP_BASE + 5).contains(&id) => {
                let gaps = [0, 2, 4, 6, 8];
                self.cfg.gap = gaps[id - IDM_GAP_BASE];
                self.save_and_refresh();
            }
            _ => {}
        }
    }
}

unsafe fn append_str(menu: HMENU, flags: UINT, id: usize, text: &str) {
    let wide = to_wide_null(text);
    AppendMenuW(menu, flags, id, wide.as_ptr());
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
        WM_TRAYICON => {
            let ev = (lparam as u32) & 0xFFFF;
            if let Some(state) = ptr.as_mut() {
                if ev == WM_RBUTTONUP || ev == WM_CONTEXTMENU {
                    state.show_tray_menu();
                    return 0;
                } else if ev == WM_LBUTTONUP {
                    state.cfg.visible = !state.cfg.visible;
                    state.save_and_refresh();
                    return 0;
                }
            }
            0
        }
        WM_HOTKEY => {
            if let Some(state) = ptr.as_mut() {
                state.handle_hotkey(wparam as INT);
            }
            0
        }
        WM_COMMAND => {
            if let Some(state) = ptr.as_mut() {
                state.handle_command(wparam & 0xFFFF);
            }
            0
        }
        WM_DISPLAYCHANGE => {
            if let Some(state) = ptr.as_ref() {
                state.update_overlay();
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            remove_tray_icon(hwnd);
            unregister_hotkeys(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn add_tray_icon(hwnd: HWND, hicon: HICON) {
    let mut nid = NOTIFYICONDATAW {
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: hicon,
        ..Default::default()
    };
    copy_wide_trunc(&mut nid.szTip, "RustHair - Clic izq: ocultar/mostrar | Clic der: menu");
    Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn register_hotkeys(hwnd: HWND) {
    RegisterHotKey(hwnd, HK_TOGGLE, MOD_NOREPEAT, VK_F8);
    RegisterHotKey(hwnd, HK_NEXT_STYLE, MOD_NOREPEAT, VK_F9);
    RegisterHotKey(hwnd, HK_NEXT_COLOR, MOD_NOREPEAT, VK_F10);

    let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
    RegisterHotKey(hwnd, HK_MOVE_UP, mods, VK_UP);
    RegisterHotKey(hwnd, HK_MOVE_DOWN, mods, VK_DOWN);
    RegisterHotKey(hwnd, HK_MOVE_LEFT, mods, VK_LEFT);
    RegisterHotKey(hwnd, HK_MOVE_RIGHT, mods, VK_RIGHT);
    RegisterHotKey(hwnd, HK_CENTER, mods, VK_0);
    RegisterHotKey(hwnd, HK_SIZE_UP, mods, VK_PRIOR);
    RegisterHotKey(hwnd, HK_SIZE_DOWN, mods, VK_NEXT);
    RegisterHotKey(hwnd, HK_QUIT, mods, VK_Q);
}

unsafe fn unregister_hotkeys(hwnd: HWND) {
    for id in HK_TOGGLE..=HK_QUIT {
        UnregisterHotKey(hwnd, id);
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();

        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide_null("RustHairOverlayClass");
        let window_name = to_wide_null("RustHair");
        let hicon = LoadIconW(null_mut(), IDI_APPLICATION);
        let hcursor = LoadCursorW(null_mut(), IDC_ARROW);

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: hicon,
            hCursor: hcursor,
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: hicon,
        };

        if RegisterClassExW(&wc) == 0 {
            return;
        }

        let ex_style = WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE;

        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            128,
            128,
            null_mut(),
            null_mut(),
            hinstance,
            null_mut(),
        );

        if hwnd.is_null() {
            return;
        }

        let cfg = Config::load();
        // Si no existe crosshair.cfg lo creamos con los valores por defecto
        if !Config::config_path().exists() {
            cfg.save();
        }

        let mut state = Box::new(AppState { hwnd, cfg });
        let state_ptr = state.as_mut() as *mut AppState;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        add_tray_icon(hwnd, hicon);
        register_hotkeys(hwnd);
        state.update_overlay();

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
