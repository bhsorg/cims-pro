use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use serde::Serialize;

#[allow(dead_code)] // screen sharing disabled in CIMS; kept for possible re-enable
mod screen_capture;
mod ws_client;
mod admin_commands;
mod examinations;
use examinations::*;
mod kiosk_lock;
mod sync_client;
mod teacher_manage;
mod crash_report;
use teacher_manage::*;


#[derive(Serialize, Clone)]
pub struct InstalledApp {
    name: String,
    path: String,
    icon: Option<String>,
}

static APPS_CACHE: OnceLock<Vec<InstalledApp>> = OnceLock::new();

fn base64_encode(data: &[u8]) -> String {
    const CHARSET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        match chunk.len() {
            3 => {
                let val = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
                result.push(CHARSET[((val >> 18) & 63) as usize] as char);
                result.push(CHARSET[((val >> 12) & 63) as usize] as char);
                result.push(CHARSET[((val >> 6) & 63) as usize] as char);
                result.push(CHARSET[(val & 63) as usize] as char);
            }
            2 => {
                let val = ((chunk[0] as u32) << 8) | (chunk[1] as u32);
                result.push(CHARSET[((val >> 10) & 63) as usize] as char);
                result.push(CHARSET[((val >> 4) & 63) as usize] as char);
                result.push(CHARSET[((val << 2) & 63) as usize] as char);
                result.push('=');
            }
            1 => {
                let val = chunk[0] as u32;
                result.push(CHARSET[((val >> 2) & 63) as usize] as char);
                result.push(CHARSET[((val << 4) & 63) as usize] as char);
                result.push('=');
                result.push('=');
            }
            _ => unreachable!(),
        }
    }
    result
}

#[cfg(target_os = "windows")]
mod win_icon {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    type HANDLE = *mut std::ffi::c_void;
    type HICON = HANDLE;
    type HDC = HANDLE;
    type HBITMAP = HANDLE;
    type HWND = HANDLE;

    #[repr(C)]
    struct SHFILEINFOW {
        h_icon: HICON,
        i_icon: std::ffi::c_int,
        dw_attributes: u32,
        sz_display_name: [u16; 260],
        sz_type_name: [u16; 80],
    }

    #[repr(C)]
    struct ICONINFO {
        f_icon: std::ffi::c_int,
        x_hotspot: u32,
        y_hotspot: u32,
        hbm_mask: HBITMAP,
        hbm_color: HBITMAP,
    }

    #[repr(C)]
    struct BITMAP {
        bm_type: i32,
        bm_width: i32,
        bm_height: i32,
        bm_width_bytes: i32,
        bm_planes: u16,
        bm_bits_pixel: u16,
        bm_bits: *mut std::ffi::c_void,
    }

    #[repr(C)]
    struct BITMAPINFOHEADER {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[repr(C)]
    struct BITMAPINFO {
        bmi_header: BITMAPINFOHEADER,
        bmi_colors: [u32; 1],
    }

    const SHGFI_ICON: u32 = 0x000000100;
    const SHGFI_LARGEICON: u32 = 0x000000000;
    const DIB_RGB_COLORS: u32 = 0;

    extern "system" {
        fn SHGetFileInfoW(
            pszPath: *const u16,
            dwFileAttributes: u32,
            psfi: *mut SHFILEINFOW,
            cbFileInfo: u32,
            uFlags: u32,
        ) -> usize;

        fn GetIconInfo(hIcon: HICON, piconinfo: *mut ICONINFO) -> std::ffi::c_int;
        fn GetObjectW(hgdiobj: HANDLE, cbBuffer: std::ffi::c_int, lpvObject: *mut std::ffi::c_void) -> std::ffi::c_int;
        fn GetDC(hWnd: HWND) -> HDC;
        fn ReleaseDC(hWnd: HWND, hDC: HDC) -> std::ffi::c_int;
        #[allow(clashing_extern_declarations)]
        fn GetDIBits(
            hdc: HDC,
            hbm: HBITMAP,
            start: u32,
            cLines: u32,
            lpvBits: *mut std::ffi::c_void,
            lpbmi: *mut BITMAPINFO,
            usage: u32,
        ) -> std::ffi::c_int;
        fn DeleteObject(ho: HANDLE) -> std::ffi::c_int;
        fn DestroyIcon(hIcon: HICON) -> std::ffi::c_int;
    }

    pub fn get_icon_base64(file_path: &Path) -> Option<String> {
        let mut path_u16: Vec<u16> = file_path.as_os_str().encode_wide().collect();
        path_u16.push(0);

        let mut shfi = unsafe { std::mem::zeroed::<SHFILEINFOW>() };
        let res = unsafe {
            SHGetFileInfoW(
                path_u16.as_ptr(),
                0,
                &mut shfi,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            )
        };

        if res == 0 || shfi.h_icon.is_null() {
            return None;
        }

        let mut icon_info = unsafe { std::mem::zeroed::<ICONINFO>() };
        if unsafe { GetIconInfo(shfi.h_icon, &mut icon_info) } == 0 {
            unsafe { DestroyIcon(shfi.h_icon) };
            return None;
        }

        let mut bmp = unsafe { std::mem::zeroed::<BITMAP>() };
        unsafe {
            GetObjectW(
                icon_info.hbm_color,
                std::mem::size_of::<BITMAP>() as std::ffi::c_int,
                &mut bmp as *mut BITMAP as *mut std::ffi::c_void,
            );
        }

        let width = bmp.bm_width;
        let height = bmp.bm_height;

        let hdc = unsafe { GetDC(std::ptr::null_mut()) };
        let mut bmi = BITMAPINFO {
            bmi_header: BITMAPINFOHEADER {
                bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                bi_width: width,
                bi_height: -height,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: (width * height * 4) as u32,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };

        let mut buf = vec![0u8; (width * height * 4) as usize];
        unsafe {
            GetDIBits(
                hdc,
                icon_info.hbm_color,
                0,
                height as u32,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                &mut bmi,
                DIB_RGB_COLORS,
            );
            ReleaseDC(std::ptr::null_mut(), hdc);
        }

        unsafe {
            DeleteObject(icon_info.hbm_color);
            DeleteObject(icon_info.hbm_mask);
            DestroyIcon(shfi.h_icon);
        }

        // Convert BGRA to RGBA
        for chunk in buf.chunks_exact_mut(4) {
            let b = chunk[0];
            let r = chunk[2];
            chunk[0] = r;
            chunk[2] = b;
        }

        // Encode RGBA buffer as transparent PNG
        let img = image::RgbaImage::from_raw(width as u32, height as u32, buf)?;
        let mut png_buf = std::io::Cursor::new(Vec::new());
        let encoder = image::codecs::png::PngEncoder::new(&mut png_buf);
        img.write_with_encoder(encoder).ok()?;

        Some(format!("data:image/png;base64,{}", super::base64_encode(&png_buf.into_inner())))
    }
}

fn scan_dir_recursive(dir: &Path, apps: &mut Vec<InstalledApp>, depth: usize) {
    if depth > 4 || apps.len() >= 100 {
        return;
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let dir_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                if dir_name.contains("administrative tools") || 
                   dir_name.contains("system tools") || 
                   dir_name.contains("powershell") ||
                   dir_name.contains("accessories") {
                    continue;
                }
                scan_dir_recursive(&path, apps, depth + 1);
            } else if path.extension().and_then(|s| s.to_str()) == Some("lnk") {
                if let Some(file_name) = path.file_stem().and_then(|s| s.to_str()) {
                    let name_lower = file_name.to_lowercase();
                    if !name_lower.contains("uninstall") &&
                       !name_lower.contains("help") &&
                       !name_lower.contains("readme") &&
                       !name_lower.contains("documentation") &&
                       !name_lower.contains("license") &&
                       !name_lower.contains("setup") &&
                       !name_lower.contains("website") {
                        
                        #[cfg(target_os = "windows")]
                        let icon_base64 = win_icon::get_icon_base64(&path);
                        #[cfg(not(target_os = "windows"))]
                        let icon_base64 = None;

                        apps.push(InstalledApp {
                            name: file_name.to_string(),
                            path: path.to_string_lossy().to_string(),
                            icon: icon_base64,
                        });
                    }
                }
            }
        }
    }
}

fn scan_desktop_dir(dir: &Path, apps: &mut Vec<InstalledApp>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                if ext == "lnk" || ext == "exe" {
                    if let Some(file_name) = path.file_stem().and_then(|s| s.to_str()) {
                        let name_lower = file_name.to_lowercase();
                        if name_lower == "desktop" || name_lower.contains("desktop.ini") {
                            continue;
                        }
                        if !name_lower.contains("uninstall") &&
                           !name_lower.contains("help") &&
                           !name_lower.contains("readme") &&
                           !name_lower.contains("documentation") &&
                           !name_lower.contains("license") &&
                           !name_lower.contains("setup") &&
                           !name_lower.contains("website") {
                            
                            #[cfg(target_os = "windows")]
                            let icon_base64 = win_icon::get_icon_base64(&path);
                            #[cfg(not(target_os = "windows"))]
                            let icon_base64 = None;

                            apps.push(InstalledApp {
                                name: file_name.to_string(),
                                path: path.to_string_lossy().to_string(),
                                icon: icon_base64,
                            });
                        }
                    }
                }
            }
        }
    }
}

fn is_self_app_shortcut(name: &str, path: &str) -> bool {
    let n = name.trim().to_lowercase();
    let p = path.trim().to_lowercase();
    n == "cims"
        || n.contains("cims pro")
        || n.contains("cims-pro")
        || p.contains("cims pro")
        || p.contains("cims-pro")
}

#[tauri::command]
fn get_desktop_shortcuts() -> Vec<InstalledApp> {
    let mut apps = Vec::new();
    
    // 1. Common Desktop folder
    let public_desktop = Path::new(r"C:\Users\Public\Desktop");
    if public_desktop.exists() {
        scan_desktop_dir(public_desktop, &mut apps);
    }

    // 2. User Desktop folder
    if let Some(user_profile) = std::env::var_os("USERPROFILE") {
        let user_desktop = PathBuf::from(user_profile).join("Desktop");
        if user_desktop.exists() {
            scan_desktop_dir(&user_desktop, &mut apps);
        }
    }

    apps.retain(|a| !is_self_app_shortcut(&a.name, &a.path));

    // Sort apps alphabetically by name
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps.dedup_by(|a, b| a.name.to_lowercase() == b.name.to_lowercase());

    apps
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn get_installed_apps() -> Vec<InstalledApp> {
    APPS_CACHE.get_or_init(|| {
        let mut apps = Vec::new();
        
        // 1. Common Start Menu folder
        let common_start_menu = Path::new(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs");
        if common_start_menu.exists() {
            scan_dir_recursive(common_start_menu, &mut apps, 0);
        }

        // 2. User Start Menu folder
        if let Some(app_data) = std::env::var_os("APPDATA") {
            let user_start_menu = PathBuf::from(app_data).join(r"Microsoft\Windows\Start Menu\Programs");
            if user_start_menu.exists() {
                scan_dir_recursive(&user_start_menu, &mut apps, 0);
            }
        }

        apps.retain(|a| !is_self_app_shortcut(&a.name, &a.path));

        // Sort apps alphabetically by name
        apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        apps.dedup_by(|a, b| a.name.to_lowercase() == b.name.to_lowercase());

        apps
    }).clone()
}

#[cfg(target_os = "windows")]
fn parse_reg_output(stdout_bytes: Vec<u8>) -> Option<PathBuf> {
    let stdout = String::from_utf8_lossy(&stdout_bytes);
    for line in stdout.lines() {
        if line.contains("REG_SZ") || line.contains("REG_EXPAND_SZ") {
            let parts: Vec<&str> = line.split("REG_SZ").collect();
            let val = if parts.len() > 1 {
                parts[1]
            } else {
                let parts_expand: Vec<&str> = line.split("REG_EXPAND_SZ").collect();
                if parts_expand.len() > 1 {
                    parts_expand[1]
                } else {
                    continue;
                }
            };
            let trimmed = val.trim();
            let cleaned = trimmed.trim_matches('"');
            if !cleaned.is_empty() {
                return Some(PathBuf::from(cleaned));
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn resolve_executable_path(exe_name: &str) -> Option<PathBuf> {
    // 1. Check registry HKLM App Paths
    let path_hklm = format!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}", exe_name);
    if let Ok(output) = Command::new("reg.exe")
        .args(&["query", &path_hklm, "/ve"])
        .output()
    {
        if output.status.success() {
            if let Some(path) = parse_reg_output(output.stdout) {
                if path.exists() {
                    return Some(path);
                }
            }
        }
    }

    // 2. Check registry HKCU App Paths
    let path_hkcu = format!(r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}", exe_name);
    if let Ok(output) = Command::new("reg.exe")
        .args(&["query", &path_hkcu, "/ve"])
        .output()
    {
        if output.status.success() {
            if let Some(path) = parse_reg_output(output.stdout) {
                if path.exists() {
                    return Some(path);
                }
            }
        }
    }

    // 3. Check system PATH using where.exe
    if let Ok(output) = Command::new("where.exe")
        .arg(exe_name)
        .output()
    {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(line) = stdout.lines().next() {
                let path = PathBuf::from(line.trim());
                if path.exists() {
                    return Some(path);
                }
            }
        }
    }

    // 4. Check common installation directories
    let common_dirs = [
        r"C:\Windows\System32",
        r"C:\Windows",
        r"C:\Program Files\Microsoft Office\root\Office16",
        r"C:\Program Files (x86)\Microsoft Office\root\Office16",
        r"C:\Program Files\Microsoft Office\Office16",
        r"C:\Program Files (x86)\Microsoft Office\Office16",
        r"C:\Program Files\Microsoft Office\Office15",
        r"C:\Program Files (x86)\Microsoft Office\Office15",
        r"C:\Program Files\Microsoft Office\Office14",
        r"C:\Program Files (x86)\Microsoft Office\Office14",
        r"C:\Program Files\Microsoft Office\root\Office15",
        r"C:\Program Files (x86)\Microsoft Office\root\Office15",
    ];
    for dir in &common_dirs {
        let path = Path::new(dir).join(exe_name);
        if path.exists() {
            return Some(path);
        }
    }

    None
}

fn load_avatar_as_base64(path_opt: Option<String>) -> Option<String> {
    let path_str = path_opt?;
    if path_str.trim().is_empty() {
        return None;
    }
    
    if path_str.starts_with("data:") || path_str.starts_with("http://") || path_str.starts_with("https://") {
        return Some(path_str);
    }
    
    if let Ok(data) = std::fs::read(&path_str) {
        let ext = std::path::Path::new(&path_str)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("jpg")
            .to_lowercase();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "jpg" | "jpeg" => "image/jpeg",
            _ => "image/jpeg"
        };
        let b64 = base64_encode(&data);
        return Some(format!("data:{};base64,{}", mime, b64));
    }
    
    None
}

fn guess_gender_from_name(name: &str) -> String {
    let lower = name.to_lowercase();
    if lower.contains("mrs.") || lower.contains("miss.") || lower.contains("ms.") || lower.contains("female") || lower.contains("sister") {
        "Female".to_string()
    } else {
        "Male".to_string()
    }
}

#[tauri::command]
fn check_app_installed(exe_name: String) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        Ok(resolve_executable_path(&exe_name).is_some())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let output = Command::new("which")
            .arg(&exe_name)
            .output()
            .map_err(|e| format!("Failed to check app: {}", e))?;
        Ok(output.status.success())
    }
}

#[tauri::command]
fn launch_app(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let target_path = if !path.contains('\\') && !path.contains('/') {
            resolve_executable_path(&path)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or(path)
        } else {
            path
        };

        let path_lower = target_path.to_lowercase();
        if path_lower.ends_with(".exe") && Path::new(&target_path).exists() {
            // Spawn the executable directly so we don't depend on explorer.exe exit code
            match Command::new(&target_path).spawn() {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to launch executable: {}", e)),
            }
        } else {
            // For folders, URLs, and other shell links, use explorer.exe and spawn asynchronously
            match Command::new("explorer.exe").arg(&target_path).spawn() {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to launch via explorer: {}", e)),
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err("Unsupported operating system".to_string())
    }
}

pub(crate) fn normalize_sqlite_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.starts_with("\\\\") || trimmed.starts_with("//") {
        let normalized = trimmed.replace('\\', "/");
        format!("sqlite:{}?mode=rwc", normalized)
    } else {
        let normalized = trimmed.replace('\\', "/");
        format!("sqlite:///{}?mode=rwc", normalized)
    }
}

pub(crate) async fn ensure_cims_sqlite_schema(pool: &sqlx::SqlitePool) -> Result<(), String> {
    let ddl_statements = [
        "CREATE TABLE IF NOT EXISTS bussiness (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            bussiness_name TEXT,
            address TEXT,
            owner TEXT,
            phone TEXT,
            email TEXT,
            logo BLOB
        )",
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            full_name TEXT NOT NULL,
            username TEXT NOT NULL UNIQUE,
            password TEXT NOT NULL,
            role_id INTEGER DEFAULT 4,
            status INTEGER DEFAULT 1,
            avatar TEXT,
            userable_type TEXT,
            userable_id INTEGER,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS faculty (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            employee_id TEXT UNIQUE NOT NULL,
            first_name TEXT NOT NULL,
            last_name TEXT NOT NULL,
            email TEXT,
            phone TEXT,
            aadhar_no TEXT,
            date_of_birth TEXT,
            gender TEXT,
            address TEXT,
            qualification TEXT,
            department TEXT,
            designation TEXT,
            salary REAL DEFAULT 0,
            joining_date TEXT,
            avatar TEXT,
            status INTEGER DEFAULT 1,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
        "CREATE TABLE IF NOT EXISTS courses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            course_code TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL DEFAULT '',
            short_name TEXT,
            description TEXT,
            department_id INTEGER,
            duration INTEGER,
            duration_type TEXT DEFAULT 'monthly',
            admission_fee REAL NOT NULL DEFAULT 0.0,
            total_fee REAL NOT NULL DEFAULT 0.0,
            monthly_fee REAL NOT NULL DEFAULT 0.0,
            quarterly_fee REAL NOT NULL DEFAULT 0.0,
            semester_fee REAL NOT NULL DEFAULT 0.0,
            gst_available INTEGER DEFAULT 0,
            gst_rate REAL DEFAULT 0.0,
            no_of_exam INTEGER DEFAULT 0,
            status INTEGER DEFAULT 1,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS institute_students (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id TEXT NOT NULL UNIQUE,
            first_name TEXT NOT NULL,
            middle_name TEXT,
            last_name TEXT NOT NULL,
            dob TEXT,
            gender TEXT,
            maternal_status TEXT,
            father_name TEXT,
            mother_name TEXT,
            social_category TEXT,
            nationality TEXT DEFAULT 'Indian',
            aadhar_no TEXT UNIQUE,
            address TEXT,
            pincode TEXT,
            phone TEXT,
            whatsapp TEXT,
            guardian_contact TEXT,
            avatar TEXT,
            created_at TEXT,
            modified_at TEXT,
            suspended_at TEXT,
            deleted_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS institute_academics (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id INTEGER NOT NULL,
            course_id INTEGER,
            theory_id INTEGER,
            practical_id INTEGER,
            register_date TEXT,
            lab_hour TEXT,
            created_by TEXT,
            status INTEGER DEFAULT 1,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS institute_student_fee (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            academic_id INTEGER NOT NULL UNIQUE,
            total_fees REAL NOT NULL DEFAULT 0.0,
            regular_fee REAL DEFAULT 0.0,
            reciept_no TEXT,
            next_due_date TEXT,
            payment_schedule TEXT,
            discount_type TEXT,
            discount_value REAL DEFAULT 0.0,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS institute_student_account (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id INTEGER NOT NULL UNIQUE,
            login_id TEXT NOT NULL UNIQUE,
            password TEXT NOT NULL,
            created_by TEXT,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS institute_payments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            payment_date TEXT NOT NULL,
            payment_mode TEXT NOT NULL DEFAULT 'Cash',
            reference_no TEXT,
            receipt_no TEXT,
            period_from TEXT,
            period_to TEXT,
            remarks TEXT,
            created_by TEXT,
            cash_amount REAL DEFAULT 0.0,
            upi_amount REAL DEFAULT 0.0,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            modified_at TEXT DEFAULT CURRENT_TIMESTAMP
        )",
        "CREATE TABLE IF NOT EXISTS institute_attendance (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            student_id INTEGER NOT NULL,
            course_id INTEGER,
            theory_id INTEGER,
            practical_id INTEGER,
            date TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'Present',
            remarks TEXT,
            marked_by INTEGER NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            UNIQUE(student_id, course_id, theory_id, practical_id, date)
        )",
        "CREATE TABLE IF NOT EXISTS client_pcs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pc_name TEXT NOT NULL,
            ip_address TEXT NOT NULL,
            machine_no INTEGER NOT NULL DEFAULT 0,
            machine_code TEXT NOT NULL,
            pc_password TEXT,
            status INTEGER NOT NULL DEFAULT 1,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
        "CREATE TABLE IF NOT EXISTS login_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            pc_name TEXT,
            pc_user_name TEXT,
            ip_address TEXT,
            usage_minute INTEGER DEFAULT 0,
            login_at TEXT,
            logout_at TEXT,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS lab_hour_adjustments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            target_date TEXT NOT NULL,
            scope_type TEXT NOT NULL,
            target_id INTEGER NOT NULL,
            adjusted_minutes INTEGER NOT NULL,
            reason TEXT,
            created_at TEXT,
            sync_uid TEXT
        )",
        "CREATE TABLE IF NOT EXISTS notifications (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            message TEXT NOT NULL,
            target_type TEXT NOT NULL,
            target_role INTEGER,
            target_user_id INTEGER,
            sender_id INTEGER NOT NULL,
            from_date TEXT,
            to_date TEXT,
            is_strict INTEGER DEFAULT 0,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
        "CREATE TABLE IF NOT EXISTS notification_reads (
            user_id INTEGER NOT NULL,
            notification_id INTEGER NOT NULL,
            read_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            PRIMARY KEY (user_id, notification_id)
        )",
        "CREATE INDEX IF NOT EXISTS idx_notifications_target_created ON notifications (target_type, target_role, created_at)",
        "CREATE INDEX IF NOT EXISTS idx_users_role_id ON users (role_id, id)",
        "CREATE TABLE IF NOT EXISTS question_bank (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            department_id INTEGER,
            question_type TEXT NOT NULL,
            question_language TEXT NOT NULL DEFAULT 'english',
            difficulty_level TEXT NOT NULL,
            question_text TEXT NOT NULL,
            question_text_secondary TEXT,
            attachment_url TEXT,
            default_marks REAL NOT NULL DEFAULT 1.0,
            negative_marks REAL NOT NULL DEFAULT 0.0,
            explanation TEXT,
            status INTEGER DEFAULT 1,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS question_options (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            question_id INTEGER NOT NULL,
            option_text TEXT NOT NULL,
            option_text_secondary TEXT,
            is_correct INTEGER DEFAULT 0,
            display_order INTEGER
        )",
        "CREATE TABLE IF NOT EXISTS question_courses (
            question_id INTEGER NOT NULL,
            course_id INTEGER NOT NULL,
            PRIMARY KEY (question_id, course_id)
        )",
        "CREATE TABLE IF NOT EXISTS question_syllabus (
            question_id INTEGER NOT NULL,
            syllabus_id INTEGER NOT NULL,
            PRIMARY KEY (question_id, syllabus_id)
        )",
        "CREATE TABLE IF NOT EXISTS institute_exams (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exam_title TEXT NOT NULL,
            course_id INTEGER NOT NULL,
            total_marks REAL NOT NULL,
            passing_marks REAL NOT NULL,
            duration_minutes INTEGER NOT NULL,
            instructions TEXT,
            negative_marks REAL,
            status INTEGER DEFAULT 0,
            created_at TEXT,
            modified_at TEXT
        )",
        "CREATE TABLE IF NOT EXISTS exam_questions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exam_id INTEGER NOT NULL,
            question_id INTEGER NOT NULL,
            marks_override REAL,
            question_order INTEGER NOT NULL
        )",
        "CREATE TABLE IF NOT EXISTS exam_assignments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            exam_id INTEGER NOT NULL,
            department_id INTEGER,
            course_id INTEGER,
            syllabus_id INTEGER,
            theory_id INTEGER,
            practical_id INTEGER,
            student_id INTEGER,
            start_time TEXT,
            end_time TEXT,
            status INTEGER DEFAULT 1,
            created_at TEXT,
            modified_at TEXT
        )",
    ];

    for sql in ddl_statements {
        sqlx::query(sql)
            .execute(pool)
            .await
            .map_err(|e| format!("Failed to initialize local SQLite schema: {}", e))?;
    }
    Ok(())
}

static WAL_INITIALIZED_PATHS: OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = OnceLock::new();

// One reused pool per DB path/URL for the whole process. Opening a fresh
// pool per command made every PC hand-shake/auth per query and exhausted
// the server when all PCs polled at once.
static SQLITE_POOLS: OnceLock<tokio::sync::Mutex<std::collections::HashMap<String, sqlx::SqlitePool>>> = OnceLock::new();
static MYSQL_POOLS: OnceLock<tokio::sync::Mutex<std::collections::HashMap<String, sqlx::MySqlPool>>> = OnceLock::new();

pub(crate) async fn get_mysql_pool(url: &str) -> Result<sqlx::MySqlPool, String> {
    let key = url.trim().to_string();
    let cache = MYSQL_POOLS.get_or_init(|| tokio::sync::Mutex::new(std::collections::HashMap::new()));
    let mut guard = cache.lock().await;
    if let Some(pool) = guard.get(&key) {
        return Ok(pool.clone());
    }
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(5)
        .min_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&key)
        .await
        .map_err(|e| format!("Database connection failed: {}", e))?;
    guard.insert(key, pool.clone());
    Ok(pool)
}

static MYSQL_NOTIFICATION_INDEXES_DONE: OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> = OnceLock::new();

/// Best-effort (once per process per DB): index the notification poll query.
/// Errors are ignored (table may not exist yet, index may already exist, or
/// the DB user may lack DDL rights — the query still works, just unindexed).
pub(crate) async fn ensure_notification_indexes_mysql(pool: &sqlx::MySqlPool, key: &str) {
    {
        let set = MYSQL_NOTIFICATION_INDEXES_DONE.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
        if !guard.insert(key.trim().to_string()) {
            return;
        }
    }
    for idx_sql in [
        "CREATE INDEX idx_notifications_target_created ON notifications (target_type, target_role, created_at)",
        "CREATE INDEX idx_notification_reads_user ON notification_reads (user_id, notification_id)",
        "CREATE INDEX idx_users_role_id ON users (role_id, id)",
    ] {
        let _ = sqlx::query(idx_sql).execute(pool).await;
    }
}

pub(crate) async fn connect_sqlite(path: &str) -> Result<sqlx::SqlitePool, String> {
    let trimmed = path.trim();
    let normalized_key = trimmed.replace('\\', "/").to_ascii_lowercase();

    let cache = SQLITE_POOLS.get_or_init(|| tokio::sync::Mutex::new(std::collections::HashMap::new()));
    // Held across pool creation so concurrent first calls share one pool.
    let mut guard = cache.lock().await;
    if let Some(pool) = guard.get(&normalized_key) {
        return Ok(pool.clone());
    }

    if let Some(parent) = Path::new(trimmed).parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            let _ = fs::create_dir_all(parent);
        }
    }

    let needs_wal = {
        let set = WAL_INITIALIZED_PATHS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let guard = set.lock().unwrap_or_else(|e| e.into_inner());
        !guard.contains(&normalized_key)
    };

    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
    use std::str::FromStr;

    let url = normalize_sqlite_path(trimmed);
    let mut opts = SqliteConnectOptions::from_str(&url)
        .map_err(|e| format!("Invalid SQLite path: {}", e))?
        .create_if_missing(true)
        .busy_timeout(std::time::Duration::from_secs(30))
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true);

    if needs_wal {
        opts = opts.journal_mode(SqliteJournalMode::Wal);
    }

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(30))
        .connect_with(opts)
        .await
        .map_err(|e| format!("Connection failed: {}", e))?;

    if needs_wal {
        let set = WAL_INITIALIZED_PATHS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        if let Ok(mut guard) = set.lock() {
            guard.insert(normalized_key.clone());
        }
    }

    // Best-effort indexes for the notification poll (tables may not exist yet).
    for idx_sql in [
        "CREATE INDEX IF NOT EXISTS idx_notifications_target_created ON notifications (target_type, target_role, created_at)",
        "CREATE INDEX IF NOT EXISTS idx_users_role_id ON users (role_id, id)",
    ] {
        let _ = sqlx::query(idx_sql).execute(&pool).await;
    }

    guard.insert(normalized_key, pool.clone());
    Ok(pool)
}

#[tauri::command]
async fn test_sqlite_connection(path: String) -> Result<String, String> {
    let pool = connect_sqlite(&path).await?;
    ensure_cims_sqlite_schema(&pool).await?;
    let result: String = sqlx::query_scalar("SELECT 'OK'")
        .fetch_one(&pool)
        .await
        .map_err(|e| format!("Query failed: {}", e))?;
    Ok(result)
}

#[tauri::command]
async fn test_mysql_connection(url: String) -> Result<String, String> {
    let pool = get_mysql_pool(&url).await?;
    let result: String = sqlx::query_scalar("SELECT 'OK'")
        .fetch_one(&pool)
        .await
        .map_err(|e| format!("Query failed: {}", e))?;
    Ok(result)
}

#[tauri::command]
async fn verify_terminal(
    db_type: String,
    db_path: String,
    pc_name: String,
    ip_address: String,
    machine_no: i64,
    machine_code: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<bool, String> {
    let hub_cfg = { sync_state.lock().await.config.clone() };
    if hub_cfg.paired {
        return sync_client::verify_terminal_with_hub(
            &hub_cfg,
            &pc_name,
            &ip_address,
            machine_no,
            &machine_code,
        )
        .await;
    }
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        
        let record: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM client_pcs WHERE pc_name = ? AND ip_address = ? AND machine_no = ? AND machine_code = ?"
        )
        .bind(&pc_name)
        .bind(&ip_address)
        .bind(machine_no)
        .bind(&machine_code)
        .fetch_optional(&pool)
        .await
        .map_err(|e| format!("Query failed: {}. Make sure client_pcs table exists.", e))?;
        
        if let Some((id,)) = record {
            sqlx::query("UPDATE client_pcs SET status = 1, updated_at = datetime('now') WHERE id = ?")
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|e| format!("Failed to update terminal status: {}", e))?;
            Ok(true)
        } else {
            Ok(false)
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;
            
        let record: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM client_pcs WHERE pc_name = ? AND ip_address = ? AND machine_no = ? AND machine_code = ?"
        )
        .bind(&pc_name)
        .bind(&ip_address)
        .bind(machine_no)
        .bind(&machine_code)
        .fetch_optional(&pool)
        .await
        .map_err(|e| format!("Query failed: {}. Make sure client_pcs table exists.", e))?;
        
        if let Some((id,)) = record {
            sqlx::query("UPDATE client_pcs SET status = 1, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
                .bind(id)
                .execute(&pool)
                .await
                .map_err(|e| format!("Failed to update terminal status: {}", e))?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[derive(serde::Serialize)]
struct SystemInfo {
    pc_name: String,
    ip_address: String,
    logged_user: String,
    session_name: String,
    client_name: String,
    is_thin_session: bool,
    suggested_pc_name: String,
}

#[cfg(target_os = "windows")]
fn query_wts_thin_client_info() -> (Option<String>, Option<String>, Option<String>) {
    const WTS_CURRENT_SERVER_HANDLE: isize = 0;
    const WTS_CURRENT_SESSION: u32 = 0xFFFF_FFFF;
    const WTS_SESSION_NAME: u32 = 1;
    const WTS_CLIENT_NAME: u32 = 10;
    const WTS_CLIENT_ADDRESS: u32 = 14;
    const AF_INET: u32 = 2;

    #[repr(C)]
    struct WtsClientAddress {
        address_family: u32,
        address: [u8; 20],
    }

    #[link(name = "wtsapi32")]
    extern "system" {
        fn WTSQuerySessionInformationW(
            h_server: isize,
            session_id: u32,
            wts_info_class: u32,
            pp_buffer: *mut *mut u8,
            p_bytes_returned: *mut u32,
        ) -> i32;
        fn WTSFreeMemory(p_memory: *mut u8);
    }

    unsafe fn query_wstring(info_class: u32) -> Option<String> {
        let mut buf: *mut u8 = std::ptr::null_mut();
        let mut bytes: u32 = 0;
        let ok = WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION,
            info_class,
            &mut buf,
            &mut bytes,
        );
        if ok == 0 || buf.is_null() || bytes < 2 {
            if !buf.is_null() {
                WTSFreeMemory(buf);
            }
            return None;
        }
        let u16_slice = std::slice::from_raw_parts(buf as *const u16, (bytes as usize) / 2);
        let len = u16_slice.iter().position(|&c| c == 0).unwrap_or(u16_slice.len());
        let value = String::from_utf16_lossy(&u16_slice[..len]).trim().to_string();
        WTSFreeMemory(buf);
        if value.is_empty() { None } else { Some(value) }
    }

    unsafe {
        let session_name = query_wstring(WTS_SESSION_NAME);
        let client_name = query_wstring(WTS_CLIENT_NAME);

        let mut client_ip: Option<String> = None;
        let mut addr_buf: *mut u8 = std::ptr::null_mut();
        let mut addr_bytes: u32 = 0;
        if WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION,
            WTS_CLIENT_ADDRESS,
            &mut addr_buf,
            &mut addr_bytes,
        ) != 0
            && !addr_buf.is_null()
            && (addr_bytes as usize) >= std::mem::size_of::<WtsClientAddress>()
        {
            let info = &*(addr_buf as *const WtsClientAddress);
            if info.address_family == AF_INET {
                let [a, b, c, d] = [
                    info.address[2],
                    info.address[3],
                    info.address[4],
                    info.address[5],
                ];
                if (a, b, c, d) != (0, 0, 0, 0) {
                    client_ip = Some(format!("{}.{}.{}.{}", a, b, c, d));
                }
            }
        }
        if !addr_buf.is_null() {
            WTSFreeMemory(addr_buf);
        }

        (session_name, client_name, client_ip)
    }
}

#[cfg(not(target_os = "windows"))]
fn query_wts_thin_client_info() -> (Option<String>, Option<String>, Option<String>) {
    (None, None, None)
}

#[tauri::command]
fn get_system_info() -> SystemInfo {
    let pc_name = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Unknown-PC".to_string());

    let logged_user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "Unknown-User".to_string());

    let (wts_session, wts_client_name, wts_client_ip) = query_wts_thin_client_info();

    let session_name = wts_session
        .or_else(|| std::env::var("SESSIONNAME").ok())
        .unwrap_or_else(|| "Console".to_string());

    let client_name = wts_client_name
        .or_else(|| std::env::var("CLIENTNAME").ok())
        .unwrap_or_default();

    let is_remote_session = !session_name.trim().is_empty()
        && !session_name.trim().eq_ignore_ascii_case("console");
    let has_distinct_client = !client_name.trim().is_empty()
        && !client_name.trim().eq_ignore_ascii_case(pc_name.trim());
    let is_thin_session = is_remote_session || has_distinct_client || wts_client_ip.is_some();

    let suggested_pc_name = if is_thin_session {
        if has_distinct_client {
            client_name.trim().to_string()
        } else {
            format!("{}-{}", pc_name.trim(), logged_user.trim())
        }
    } else {
        pc_name.clone()
    };

    let ip_address = wts_client_ip.unwrap_or_else(|| {
        std::net::UdpSocket::bind("0.0.0.0:0")
            .and_then(|socket| {
                socket.connect("8.8.8.8:80")?;
                socket.local_addr()
            })
            .map(|addr| addr.ip().to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_string())
    });

    SystemInfo {
        pc_name,
        ip_address,
        logged_user,
        session_name,
        client_name,
        is_thin_session,
        suggested_pc_name,
    }
}

// ─── Monitoring commands ────────────────────────────────────────────

type SharedWsState = std::sync::Arc<tokio::sync::Mutex<ws_client::WsState>>;

#[tauri::command]
async fn start_monitoring(
    ws_host: String,
    ws_port: String,
    pc_name: String,
    ip_address: String,
    machine_code: String,
    state: tauri::State<'_, SharedWsState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut s = state.lock().await;
    if s.is_running {
        return Ok("Already running".into());
    }

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

    s.is_running = true;
    s.shutdown_tx = Some(shutdown_tx);
    s.client_info = Some(ws_client::ClientInfo {
        pc_name: pc_name.clone(),
        ip_address: ip_address.clone(),
        machine_code: machine_code.clone(),
    });
    drop(s);

    let ws_url = format!("ws://{}:{}", ws_host, ws_port);
    let client_info = ws_client::ClientInfo {
        pc_name,
        ip_address,
        machine_code,
    };
    let state_clone = state.inner().clone();

    // Spawn the WS loop as a background task
    tokio::spawn(async move {
        ws_client::start_ws_loop(ws_url, client_info, state_clone, app, shutdown_rx).await;
    });

    Ok("Monitoring started".into())
}

#[tauri::command]
async fn stop_monitoring(
    state: tauri::State<'_, SharedWsState>,
) -> Result<String, String> {
    let mut s = state.lock().await;
    s.is_running = false;
    if let Some(sender) = s.sender.take() {
        let _ = sender.send(ws_client::OutboundMsg::Stop).await;
    }
    if let Some(shutdown_tx) = s.shutdown_tx.take() {
        let _ = shutdown_tx.send(());
    }
    Ok("Monitoring stopped".into())
}

#[tauri::command]
async fn get_ws_status(
    state: tauri::State<'_, SharedWsState>,
) -> Result<String, String> {
    let s = state.lock().await;
    Ok(s.status.to_string())
}

#[tauri::command]
async fn send_chat_to_host(
    text: String,
    state: tauri::State<'_, SharedWsState>,
) -> Result<String, String> {
    let s = state.lock().await;
    if let Some(sender) = &s.sender {
        sender.send(ws_client::OutboundMsg::Chat(text)).await
            .map_err(|e| format!("Failed to send chat: {}", e))?;
        Ok("Sent".into())
    } else {
        Err("Not connected to server".into())
    }
}

#[tauri::command]
async fn send_file_to_host(
    file_path: String,
    state: tauri::State<'_, SharedWsState>,
) -> Result<String, String> {
    let path = std::path::Path::new(&file_path);
    let filename = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();

    let data = std::fs::read(&file_path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let s = state.lock().await;
    if let Some(sender) = &s.sender {
        sender.send(ws_client::OutboundMsg::File { filename, data }).await
            .map_err(|e| format!("Failed to send file: {}", e))?;
        Ok("File sent".into())
    } else {
        Err("Not connected to server".into())
    }
}

#[tauri::command]
async fn get_client_notifications(
    db_type: String,
    db_path: String,
) -> Result<Vec<serde_json::Value>, String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let rows = sqlx::query(
            "SELECT n.id, n.title, n.message, n.created_at FROM notifications n
             LEFT JOIN notification_reads nr ON n.id = nr.notification_id AND nr.user_id = ?
             WHERE (n.target_type = 'all' OR (n.target_type = 'role' AND n.target_role = 4))
               AND nr.read_at IS NULL
             ORDER BY n.id DESC LIMIT 50"
        )
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch notifications: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.get("id");
            let title: String = r.get("title");
            let message: String = r.get("message");
            let created_at: Option<String> = r.get("created_at");
            list.push(serde_json::json!({
                "id": id,
                "title": title,
                "body": message,
                "created_at": created_at,
                "icon": "mdi-bell-outline"
            }));
        }
        Ok(list)
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        ensure_notification_indexes_mysql(&pool, &db_path).await;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let rows = sqlx::query(
            "SELECT n.id, n.title, n.message, DATE_FORMAT(n.created_at, '%Y-%m-%d %H:%i:%s') as created_at FROM notifications n
             LEFT JOIN notification_reads nr ON n.id = nr.notification_id AND nr.user_id = ?
             WHERE (n.target_type = 'all' OR (n.target_type = 'role' AND n.target_role = 4))
               AND nr.read_at IS NULL
             ORDER BY n.id DESC LIMIT 50"
        )
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch notifications: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.get("id");
            let title: String = r.get("title");
            let message: String = r.get("message");
            let created_at: Option<String> = r.get("created_at");
            list.push(serde_json::json!({
                "id": id,
                "title": title,
                "body": message,
                "created_at": created_at,
                "icon": "mdi-bell-outline"
            }));
        }
        Ok(list)
    }
}

#[tauri::command]
async fn get_all_client_notifications(
    db_type: String,
    db_path: String,
) -> Result<Vec<serde_json::Value>, String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let rows = sqlx::query(
            "SELECT n.id, n.title, n.message, n.created_at,
                    (nr.notification_id IS NOT NULL) as is_read
             FROM notifications n
             LEFT JOIN notification_reads nr ON n.id = nr.notification_id AND nr.user_id = ?
             WHERE (n.target_type = 'all' OR (n.target_type = 'role' AND n.target_role = 4))
             ORDER BY n.id DESC LIMIT 100"
        )
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch all notifications: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.get("id");
            let title: String = r.get("title");
            let message: String = r.get("message");
            let created_at: Option<String> = r.get("created_at");
            let is_read = match r.try_get::<bool, _>("is_read") {
                Ok(b) => b,
                _ => match r.try_get::<i64, _>("is_read") {
                    Ok(n) => n > 0,
                    _ => match r.try_get::<i32, _>("is_read") {
                        Ok(n) => n > 0,
                        _ => false,
                    }
                }
            };
            list.push(serde_json::json!({
                "id": id,
                "title": title,
                "body": message,
                "created_at": created_at,
                "is_read": is_read,
                "icon": "mdi-bell-outline"
            }));
        }
        Ok(list)
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        ensure_notification_indexes_mysql(&pool, &db_path).await;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let rows = sqlx::query(
            "SELECT n.id, n.title, n.message, DATE_FORMAT(n.created_at, '%Y-%m-%d %H:%i:%s') as created_at,
                    (nr.notification_id IS NOT NULL) as is_read
             FROM notifications n
             LEFT JOIN notification_reads nr ON n.id = nr.notification_id AND nr.user_id = ?
             WHERE (n.target_type = 'all' OR (n.target_type = 'role' AND n.target_role = 4))
             ORDER BY n.id DESC LIMIT 100"
        )
        .bind(user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch all notifications: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.get("id");
            let title: String = r.get("title");
            let message: String = r.get("message");
            let created_at: Option<String> = r.get("created_at");
            let is_read = match r.try_get::<bool, _>("is_read") {
                Ok(b) => b,
                _ => match r.try_get::<i64, _>("is_read") {
                    Ok(n) => n > 0,
                    _ => match r.try_get::<i32, _>("is_read") {
                        Ok(n) => n > 0,
                        _ => false,
                    }
                }
            };
            list.push(serde_json::json!({
                "id": id,
                "title": title,
                "body": message,
                "created_at": created_at,
                "is_read": is_read,
                "icon": "mdi-bell-outline"
            }));
        }
        Ok(list)
    }
}

#[tauri::command]
async fn mark_client_notification_read(
    db_type: String,
    db_path: String,
    notification_id: i64,
) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        sqlx::query(
            "INSERT OR IGNORE INTO notification_reads (user_id, notification_id) VALUES (?, ?)"
        )
        .bind(user_id)
        .bind(notification_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to mark notification as read: {}", e))?;

        Ok(())
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        sqlx::query(
            "INSERT IGNORE INTO notification_reads (user_id, notification_id) VALUES (?, ?)"
        )
        .bind(user_id)
        .bind(notification_id)
        .execute(&pool)
        .await
        .map_err(|e| format!("Failed to mark notification as read: {}", e))?;

        Ok(())
    }
}

#[tauri::command]
async fn mark_all_client_notifications_read(
    db_type: String,
    db_path: String,
) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let notif_ids: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM notifications 
             WHERE target_type = 'all' OR (target_type = 'role' AND target_role = 4)"
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch notification IDs: {}", e))?;

        for id in notif_ids {
            sqlx::query(
                "INSERT OR IGNORE INTO notification_reads (user_id, notification_id) VALUES (?, ?)"
            )
            .bind(user_id)
            .bind(id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to mark notification as read: {}", e))?;
        }

        Ok(())
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let user_id: i64 = match sqlx::query_scalar("SELECT id FROM users WHERE role_id = 4 LIMIT 1")
            .fetch_optional(&pool)
            .await {
                Ok(Some(id)) => id,
                _ => match sqlx::query_scalar("SELECT id FROM users LIMIT 1").fetch_optional(&pool).await {
                    Ok(Some(id)) => id,
                    _ => 1,
                }
            };

        let notif_ids: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM notifications 
             WHERE target_type = 'all' OR (target_type = 'role' AND target_role = 4)"
        )
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch notification IDs: {}", e))?;

        for id in notif_ids {
            sqlx::query(
                "INSERT IGNORE INTO notification_reads (user_id, notification_id) VALUES (?, ?)"
            )
            .bind(user_id)
            .bind(id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to mark notification as read: {}", e))?;
        }

        Ok(())
    }
}

fn parse_month_name(m_str: &str) -> Option<i32> {
    match m_str.to_lowercase().as_str() {
        "jan" | "january" => Some(1),
        "feb" | "february" => Some(2),
        "mar" | "march" => Some(3),
        "apr" | "april" => Some(4),
        "may" => Some(5),
        "jun" | "june" => Some(6),
        "jul" | "july" => Some(7),
        "aug" | "august" => Some(8),
        "sep" | "september" | "sept" => Some(9),
        "oct" | "october" => Some(10),
        "nov" | "november" => Some(11),
        "dec" | "december" => Some(12),
        _ => m_str.parse::<i32>().ok(),
    }
}

fn parse_date_to_days_since_epoch(date_str: &str) -> Option<i64> {
    let clean = date_str.split('T').next()?.split(' ').next()?.trim();
    let parts: Vec<&str> = if clean.contains('-') {
        clean.split('-').collect()
    } else if clean.contains('/') {
        clean.split('/').collect()
    } else {
        return None;
    };
    
    if parts.len() != 3 {
        return None;
    }
    
    let (year, month, day) = if parts[0].len() == 4 {
        (
            parts[0].parse::<i32>().ok()?,
            parse_month_name(parts[1])?,
            parts[2].parse::<i32>().ok()?,
        )
    } else if parts[2].len() == 4 {
        (
            parts[2].parse::<i32>().ok()?,
            parse_month_name(parts[1])?,
            parts[0].parse::<i32>().ok()?,
        )
    } else {
        return None;
    };
    
    let y = year as i64;
    let m = month as i64;
    let d = day as i64;
    
    let (adj_y, adj_m) = if m <= 2 {
        (y - 1, m + 12)
    } else {
        (y, m)
    };
    
    let era = (if adj_y >= 0 { adj_y } else { adj_y - 399 }) / 400;
    let y_in_era = adj_y - era * 400;
    let doy = (153 * (adj_m - 3) + 2) / 5 + d - 1;
    let doe = y_in_era * 365 + y_in_era / 4 - y_in_era / 100 + doy;
    let days = era * 146097 + doe - 719468;
    
    Some(days)
}

fn get_current_days_since_epoch() -> i64 {
    let now = std::time::SystemTime::now();
    let seconds = now.duration_since(std::time::SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    (seconds / 86400) as i64
}

fn parse_lab_hour_to_minutes(raw: Option<&str>) -> Option<i64> {
    let s = raw?.trim().to_ascii_lowercase();
    if s.is_empty() || s == "0" || s == "unlimited" {
        return None;
    }
    if s.contains("min") || s.ends_with('m') {
        let num_str: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        if let Ok(val) = num_str.parse::<f64>() {
            let mins = val.round() as i64;
            return if mins > 0 { Some(mins) } else { None };
        }
    }
    let num_str: String = s.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if let Ok(hours) = num_str.parse::<f64>() {
        let mins = (hours * 60.0).round() as i64;
        return if mins > 0 { Some(mins) } else { None };
    }
    None
}

async fn get_local_used_minutes_today(pool: &sqlx::SqlitePool, user_id: i64) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(SUM(usage_minute), 0) FROM login_history WHERE user_id = ? AND DATE(login_at, 'localtime') = DATE('now', 'localtime')"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
}

async fn resolve_local_lab_minutes(
    pool: &sqlx::SqlitePool,
    student_id: i64,
    course_id: Option<i64>,
    theory_id: Option<i64>,
    practical_id: Option<i64>,
    default_lab_hour: Option<&str>,
) -> Option<i64> {
    let checks: Vec<(&str, Option<i64>)> = vec![
        ("student", Some(student_id)),
        ("practical", practical_id),
        ("theory", theory_id),
        ("course", course_id),
    ];
    for (scope, tid_opt) in checks {
        if let Some(tid) = tid_opt {
            if tid > 0 {
                if let Ok(rows) = sqlx::query_scalar::<_, i64>(
                    "SELECT adjusted_minutes FROM lab_hour_adjustments WHERE target_date = DATE('now', 'localtime') AND scope_type = ? AND target_id = ?",
                )
                .bind(scope)
                .bind(tid)
                .fetch_all(pool)
                .await
                {
                    if !rows.is_empty() {
                        if rows.iter().any(|&m| m <= 0) {
                            return None;
                        }
                        return Some(rows.iter().sum());
                    }
                }
            }
        }
    }
    parse_lab_hour_to_minutes(default_lab_hour)
}

async fn queue_login_history_row(
    pool: &sqlx::SqlitePool,
    login_history_id: i64,
    op: &str,
) {
    use sqlx::Row;
    if let Ok(Some(r)) = sqlx::query(
        "SELECT user_id, pc_name, pc_user_name, ip_address, usage_minute, login_at, logout_at, modified_at FROM login_history WHERE id = ?"
    )
    .bind(login_history_id)
    .fetch_optional(pool)
    .await
    {
        let payload = serde_json::json!({
            "user_id": r.try_get::<i64, _>("user_id").unwrap_or(0),
            "pc_name": r.try_get::<Option<String>, _>("pc_name").ok().flatten().unwrap_or_default(),
            "pc_user_name": r.try_get::<Option<String>, _>("pc_user_name").ok().flatten().unwrap_or_default(),
            "ip_address": r.try_get::<Option<String>, _>("ip_address").ok().flatten().unwrap_or_default(),
            "usage_minute": r.try_get::<i64, _>("usage_minute").unwrap_or(0),
            "login_at": r.try_get::<Option<String>, _>("login_at").ok().flatten().unwrap_or_default(),
            "logout_at": r.try_get::<Option<String>, _>("logout_at").ok().flatten().unwrap_or_default(),
            "modified_at": r.try_get::<Option<String>, _>("modified_at").ok().flatten().unwrap_or_default(),
        });
        let uid = format!("lh_{}", login_history_id);
        let _ = sync_client::queue_cims_outbox(pool, "login_history", &uid, op, &payload).await;
    }
}

fn active_session_error(pc_name: &str) -> String {
    let pc = pc_name.trim();
    let label = if pc.is_empty() { "another PC" } else { pc };
    format!(
        "You are already logged in on another PC ({}). Please logout there first.",
        label
    )
}

fn format_terminal_label(pc: &str, pc_user: &str) -> String {
    let p = pc.trim();
    let u = pc_user.trim();
    match (p.is_empty(), u.is_empty()) {
        (false, false) => format!("{} ({})", p, u),
        (false, true) => p.to_string(),
        (true, false) => u.to_string(),
        (true, true) => "another PC".to_string(),
    }
}

async fn check_active_session_sqlite(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    current_pc: &str,
    current_pc_user: &str,
) -> Option<String> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT pc_name, pc_user_name FROM login_history
         WHERE user_id = ? AND logout_at IS NULL
           AND (COALESCE(pc_name, '') != ? OR COALESCE(pc_user_name, '') != ?)
           AND COALESCE(modified_at, login_at) >= datetime('now', '-3 minutes')
         ORDER BY id DESC LIMIT 1",
    )
    .bind(user_id)
    .bind(current_pc)
    .bind(current_pc_user)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    row.map(|r| {
        let p = r.try_get::<Option<String>, _>("pc_name").ok().flatten().unwrap_or_default();
        let u = r.try_get::<Option<String>, _>("pc_user_name").ok().flatten().unwrap_or_default();
        format_terminal_label(&p, &u)
    })
}

async fn check_active_session_mysql(
    pool: &sqlx::MySqlPool,
    user_id: i64,
    current_pc: &str,
    current_pc_user: &str,
) -> Option<String> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT pc_name, pc_user_name FROM login_history
         WHERE user_id = ? AND logout_at IS NULL
           AND (COALESCE(pc_name, '') != ? OR COALESCE(pc_user_name, '') != ?)
           AND COALESCE(modified_at, login_at) >= DATE_SUB(NOW(), INTERVAL 3 MINUTE)
         ORDER BY id DESC LIMIT 1",
    )
    .bind(user_id)
    .bind(current_pc)
    .bind(current_pc_user)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten();
    row.map(|r| {
        let p = r.try_get::<Option<String>, _>("pc_name").ok().flatten().unwrap_or_default();
        let u = r.try_get::<Option<String>, _>("pc_user_name").ok().flatten().unwrap_or_default();
        format_terminal_label(&p, &u)
    })
}

async fn close_same_pc_open_sessions_sqlite(
    pool: &sqlx::SqlitePool,
    user_id: i64,
    current_pc: &str,
    current_pc_user: &str,
) -> Vec<i64> {
    let open_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM login_history
         WHERE user_id = ? AND COALESCE(pc_name, '') = ? AND COALESCE(pc_user_name, '') = ? AND logout_at IS NULL",
    )
    .bind(user_id)
    .bind(current_pc)
    .bind(current_pc_user)
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    if !open_ids.is_empty() {
        let _ = sqlx::query(
            "UPDATE login_history
             SET usage_minute = MAX(
                     COALESCE(usage_minute, 0),
                     CAST(ROUND((julianday(COALESCE(modified_at, datetime('now'))) - julianday(login_at)) * 24.0 * 60.0) AS INTEGER)
                 ),
                 logout_at = COALESCE(modified_at, datetime('now')),
                 modified_at = datetime('now')
             WHERE user_id = ? AND COALESCE(pc_name, '') = ? AND COALESCE(pc_user_name, '') = ? AND logout_at IS NULL",
        )
        .bind(user_id)
        .bind(current_pc)
        .bind(current_pc_user)
        .execute(pool)
        .await;
    }

    open_ids
}

async fn close_same_pc_open_sessions_mysql(
    pool: &sqlx::MySqlPool,
    user_id: i64,
    current_pc: &str,
    current_pc_user: &str,
) {
    let _ = sqlx::query(
        "UPDATE login_history
         SET usage_minute = GREATEST(
                 COALESCE(usage_minute, 0),
                 TIMESTAMPDIFF(MINUTE, login_at, COALESCE(modified_at, NOW()))
             ),
             logout_at = COALESCE(modified_at, NOW()),
             modified_at = NOW()
         WHERE user_id = ? AND COALESCE(pc_name, '') = ? AND COALESCE(pc_user_name, '') = ? AND logout_at IS NULL",
    )
    .bind(user_id)
    .bind(current_pc)
    .bind(current_pc_user)
    .execute(pool)
    .await;
}

#[tauri::command]
async fn lookup_student(
    db_type: String,
    db_path: String,
    login_id: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<serde_json::Value, String> {
    let query_str = "SELECT u.id as user_id, u.full_name, u.username, u.role_id, u.status, u.avatar as user_avatar,
         s.id as student_id, s.student_id as student_code, s.first_name, s.middle_name, s.last_name, s.avatar as student_avatar, s.gender as student_gender,
         a.course_id, a.theory_id, a.practical_id, a.lab_hour,
         f.next_due_date, f.regular_fee, f.payment_schedule,
         fac.id as faculty_id, fac.employee_id as faculty_code, fac.first_name as fac_first_name, fac.last_name as fac_last_name, fac.avatar as fac_avatar, fac.gender as fac_gender
         FROM users u
         LEFT JOIN institute_students s ON u.userable_type = 'institute_student' AND u.userable_id = s.id
         LEFT JOIN institute_academics a ON s.id = a.student_id
         LEFT JOIN institute_student_fee f ON a.id = f.academic_id
         LEFT JOIN faculty fac ON u.id = fac.user_id
         WHERE u.username = ?";

    let query_str_mysql = "SELECT u.id as user_id, u.full_name, u.username, u.role_id, u.status, u.avatar as user_avatar,
         s.id as student_id, s.student_id as student_code, s.first_name, s.middle_name, s.last_name, s.avatar as student_avatar, s.gender as student_gender,
         DATE_FORMAT(f.next_due_date, '%Y-%m-%d') as next_due_date, CAST(f.regular_fee AS DOUBLE) as regular_fee, f.payment_schedule,
         fac.id as faculty_id, fac.employee_id as faculty_code, fac.first_name as fac_first_name, fac.last_name as fac_last_name, fac.avatar as fac_avatar, fac.gender as fac_gender
         FROM users u
         LEFT JOIN institute_students s ON u.userable_type = 'institute_student' AND u.userable_id = s.id
         LEFT JOIN institute_academics a ON s.id = a.student_id
         LEFT JOIN institute_student_fee f ON a.id = f.academic_id
         LEFT JOIN faculty fac ON u.id = fac.user_id
         WHERE u.username = ?";

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let row = sqlx::query(query_str)
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            let user_id_val: i64 = r.get("user_id");
            let role_id: Option<i64> = r.get("role_id");
            let level = role_id.unwrap_or(0);
            if level != 2 && level != 4 {
                return Err("Login not allowed here. Only Students and Teachers are allowed.".to_string());
            }

            let status: Option<i64> = r.get("status");
            if status.unwrap_or(1) != 1 {
                return Err("Your account has been suspended.".to_string());
            }

            if level == 4 {
                let s_id: Option<i64> = r.get("student_id");
                let s_code: Option<String> = r.get("student_code");
                let first_name: Option<String> = r.get("first_name");
                let middle_name: Option<String> = r.get("middle_name");
                let last_name: Option<String> = r.get("last_name");
                let s_avatar: Option<String> = r.get("student_avatar");
                let u_avatar: Option<String> = r.get("user_avatar");
                let s_gender: Option<String> = r.get("student_gender");
                
                let next_due_date: Option<String> = r.get("next_due_date");
                let regular_fee: Option<f64> = r.get("regular_fee");
                let payment_schedule: Option<String> = r.get("payment_schedule");
                let lab_hour: Option<String> = r.try_get("lab_hour").ok().flatten();

                // Check block status (overdue)
                if let Some(ref due_str) = next_due_date {
                    if let Some(due_days) = parse_date_to_days_since_epoch(due_str) {
                        let current_days = get_current_days_since_epoch();
                        if due_days - current_days < 0 {
                            return Err("Your account has been suspended due to unpaid fees. Please contact administration.".to_string());
                        }
                    }
                }

                // Check daily lab time limit
                let local_used = get_local_used_minutes_today(&pool, user_id_val).await;
                let course_id: Option<i64> = r.try_get("course_id").ok();
                let theory_id: Option<i64> = r.try_get("theory_id").ok();
                let practical_id: Option<i64> = r.try_get("practical_id").ok();
                let local_limit = resolve_local_lab_minutes(
                    &pool,
                    s_id.unwrap_or(0),
                    course_id,
                    theory_id,
                    practical_id,
                    lab_hour.as_deref(),
                ).await;
                let bussiness_name: Option<String> = sqlx::query_scalar("SELECT bussiness_name FROM bussiness LIMIT 1")
                    .fetch_optional(&pool)
                    .await
                    .ok()
                    .flatten();
                let current_pc = std::env::var("COMPUTERNAME").unwrap_or_default();
                let current_pc_user = std::env::var("USERNAME").unwrap_or_default();
                let local_active_pc = check_active_session_sqlite(&pool, user_id_val, &current_pc, &current_pc_user).await;

                let hub_cfg = { sync_state.lock().await.config.clone() };
                let hub_usage = sync_client::fetch_hub_usage_today(
                    &hub_cfg,
                    user_id_val,
                    Some(current_pc.as_str()),
                    Some(current_pc_user.as_str()),
                ).await;
                let (used_today, daily_limit, active_pc) = match hub_usage {
                    Some(hu) => {
                        if let Some(ref reason) = hu.schedule_blocked {
                            let pt = hu.practical_time.as_deref().unwrap_or("scheduled time");
                            let st = hu.server_time.as_deref().unwrap_or("");
                            if reason == "before" {
                                return Err(format!("PRACTICAL_NOT_STARTED|{}|{}", pt, st));
                            } else if reason == "ended" {
                                let end_t = hu.schedule_end_time.as_deref().unwrap_or("");
                                return Err(format!("PRACTICAL_WINDOW_ENDED|{}|{}|{}", pt, end_t, st));
                            }
                        }
                        (
                            local_used.max(hu.used_minutes),
                            hu.daily_lab_minutes,
                            hu.active_session_pc.or(local_active_pc),
                        )
                    }
                    None => (local_used, local_limit, local_active_pc),
                };

                if let Some(ref other_pc) = active_pc {
                    return Err(active_session_error(other_pc));
                }

                if let Some(limit) = daily_limit {
                    if used_today >= limit {
                        return Err(format!(
                            "PRACTICAL_SESSION_COMPLETED|{}|{}",
                            limit,
                            bussiness_name.unwrap_or_default()
                        ));
                    }
                }
                let remaining_lab_seconds = daily_limit.map(|limit| (limit - used_today).max(0) * 60);

                let student_id_val = s_id.unwrap_or_else(|| r.get::<i64, _>("user_id"));
                let student_code_val = s_code.unwrap_or_else(|| login_id.clone());
                let first_name_val = first_name.unwrap_or_else(|| r.get::<String, _>("full_name"));
                let last_name_val = last_name.unwrap_or_default();
                let avatar_val = load_avatar_as_base64(s_avatar.or(u_avatar));
                let gender_val = s_gender.unwrap_or_else(|| "Male".to_string());

                Ok(serde_json::json!({
                    "id": student_id_val,
                    "student_code": student_code_val,
                    "first_name": first_name_val,
                    "middle_name": middle_name,
                    "last_name": last_name_val,
                    "avatar": avatar_val,
                    "gender": gender_val,
                    "login_id": login_id,
                    "role_id": 4,
                    "next_due_date": next_due_date,
                    "regular_fee": regular_fee,
                    "payment_schedule": payment_schedule,
                    "bussiness_name": bussiness_name,
                    "daily_lab_minutes": daily_limit,
                    "used_today_minutes": used_today,
                    "remaining_lab_seconds": remaining_lab_seconds
                }))
            } else {
                let u_id: i64 = r.get("user_id");
                let full_name: String = r.get("full_name");
                let u_avatar: Option<String> = r.get("user_avatar");
                
                let faculty_id: Option<i64> = r.get("faculty_id");
                let faculty_code: Option<String> = r.get("faculty_code");
                let fac_first_name: Option<String> = r.get("fac_first_name");
                let fac_last_name: Option<String> = r.get("fac_last_name");
                let fac_avatar: Option<String> = r.get("fac_avatar");
                let fac_gender: Option<String> = r.get("fac_gender");

                let display_id = faculty_id.unwrap_or(u_id);
                let display_code = faculty_code.unwrap_or_else(|| "Teacher".to_string());
                let display_first = fac_first_name.unwrap_or_else(|| full_name.clone());
                let display_last = fac_last_name.unwrap_or_default();
                let display_avatar = load_avatar_as_base64(fac_avatar.or(u_avatar));
                let display_gender = fac_gender.unwrap_or_else(|| guess_gender_from_name(&full_name));

                Ok(serde_json::json!({
                    "id": display_id,
                    "student_code": display_code,
                    "first_name": display_first,
                    "middle_name": serde_json::Value::Null,
                    "last_name": display_last,
                    "avatar": display_avatar,
                    "gender": display_gender,
                    "login_id": login_id,
                    "role_id": 2
                }))
            }
        } else {
            Err("Student not found with this Login ID".to_string())
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let row = sqlx::query(query_str_mysql)
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            let level = r.try_get::<i64, _>("role_id")
                .or_else(|_| r.try_get::<i32, _>("role_id").map(|v| v as i64))
                .or_else(|_| r.try_get::<Option<i64>, _>("role_id").map(|v| v.unwrap_or(0)))
                .or_else(|_| r.try_get::<Option<i32>, _>("role_id").map(|v| v.unwrap_or(0) as i64))
                .unwrap_or(0);

            if level != 2 && level != 4 {
                return Err("Login not allowed here. Only Students and Teachers are allowed.".to_string());
            }

            let status_val = r.try_get::<i64, _>("status")
                .or_else(|_| r.try_get::<i32, _>("status").map(|v| v as i64))
                .or_else(|_| r.try_get::<Option<i64>, _>("status").map(|v| v.unwrap_or(1)))
                .or_else(|_| r.try_get::<Option<i32>, _>("status").map(|v| v.unwrap_or(1) as i64))
                .unwrap_or(1);

            if status_val != 1 {
                return Err("Your account has been suspended.".to_string());
            }

            if level == 4 {
                let s_id: Option<i64> = r.try_get("student_id").unwrap_or(None);
                let s_code: Option<String> = r.try_get("student_code").unwrap_or(None);
                let first_name: Option<String> = r.try_get("first_name").unwrap_or(None);
                let middle_name: Option<String> = r.try_get("middle_name").unwrap_or(None);
                let last_name: Option<String> = r.try_get("last_name").unwrap_or(None);
                let s_avatar: Option<String> = r.try_get("student_avatar").unwrap_or(None);
                let u_avatar: Option<String> = r.try_get("user_avatar").unwrap_or(None);
                let s_gender: Option<String> = r.try_get("student_gender").unwrap_or(None);

                let next_due_date: Option<String> = r.try_get("next_due_date").unwrap_or(None);
                let regular_fee: Option<f64> = r.try_get::<f64, _>("regular_fee")
                    .or_else(|_| r.try_get::<f32, _>("regular_fee").map(|v| v as f64))
                    .or_else(|_| r.try_get::<i64, _>("regular_fee").map(|v| v as f64))
                    .ok();
                let payment_schedule: Option<String> = r.try_get("payment_schedule").unwrap_or(None);

                // Check block status (overdue)
                if let Some(ref due_str) = next_due_date {
                    if let Some(due_days) = parse_date_to_days_since_epoch(due_str) {
                        let current_days = get_current_days_since_epoch();
                        if due_days - current_days < 0 {
                            return Err("Your account has been suspended due to unpaid fees. Please contact administration.".to_string());
                        }
                    }
                }

                let user_id_val = r.try_get::<i64, _>("user_id")
                    .or_else(|_| r.try_get::<i32, _>("user_id").map(|v| v as i64))
                    .unwrap_or(0);

                let current_pc = std::env::var("COMPUTERNAME").unwrap_or_default();
                let current_pc_user = std::env::var("USERNAME").unwrap_or_default();
                let active_pc = check_active_session_mysql(&pool, user_id_val, &current_pc, &current_pc_user).await;
                if let Some(ref other_pc) = active_pc {
                    return Err(active_session_error(other_pc));
                }

                let student_id_val = s_id.unwrap_or(user_id_val);
                let student_code_val = s_code.unwrap_or_else(|| login_id.clone());
                let first_name_val = first_name.unwrap_or_else(|| r.get::<String, _>("full_name"));
                let last_name_val = last_name.unwrap_or_default();
                let avatar_val = load_avatar_as_base64(s_avatar.or(u_avatar));
                let gender_val = s_gender.unwrap_or_else(|| "Male".to_string());

                Ok(serde_json::json!({
                    "id": student_id_val,
                    "student_code": student_code_val,
                    "first_name": first_name_val,
                    "middle_name": middle_name,
                    "last_name": last_name_val,
                    "avatar": avatar_val,
                    "gender": gender_val,
                    "login_id": login_id,
                    "role_id": 4,
                    "next_due_date": next_due_date,
                    "regular_fee": regular_fee,
                    "payment_schedule": payment_schedule
                }))
            } else {
                let u_id = r.try_get::<i64, _>("user_id")
                    .or_else(|_| r.try_get::<i32, _>("user_id").map(|v| v as i64))
                    .unwrap_or(0);
                let full_name: String = r.get("full_name");
                let u_avatar: Option<String> = r.try_get("user_avatar").unwrap_or(None);
                
                let faculty_id: Option<i64> = r.try_get("faculty_id").ok();
                let faculty_code: Option<String> = r.try_get("faculty_code").ok();
                let fac_first_name: Option<String> = r.try_get("fac_first_name").ok();
                let fac_last_name: Option<String> = r.try_get("fac_last_name").ok();
                let fac_avatar: Option<String> = r.try_get("fac_avatar").ok();
                let fac_gender: Option<String> = r.try_get("fac_gender").ok();

                let display_id = faculty_id.unwrap_or(u_id);
                let display_code = faculty_code.unwrap_or_else(|| "Teacher".to_string());
                let display_first = fac_first_name.unwrap_or(full_name.clone());
                let display_last = fac_last_name.unwrap_or_default();
                let display_avatar = load_avatar_as_base64(fac_avatar.or(u_avatar));
                let display_gender = fac_gender.unwrap_or_else(|| guess_gender_from_name(&full_name));

                Ok(serde_json::json!({
                    "id": display_id,
                    "student_code": display_code,
                    "first_name": display_first,
                    "middle_name": serde_json::Value::Null,
                    "last_name": display_last,
                    "avatar": display_avatar,
                    "gender": display_gender,
                    "login_id": login_id,
                    "role_id": 2
                }))
            }
        } else {
            Err("Student not found with this Login ID".to_string())
        }
    }
}

#[tauri::command]
async fn student_login(
    db_type: String,
    db_path: String,
    login_id: String,
    password_plain: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<serde_json::Value, String> {
    let query_str = "SELECT u.id as user_id, u.full_name, u.username, u.role_id, u.status, u.avatar as user_avatar, u.password as user_password,
         s.id as student_id, s.student_id as student_code, s.first_name, s.middle_name, s.last_name, s.avatar as student_avatar, s.gender as student_gender,
         a.course_id, a.theory_id, a.practical_id, a.lab_hour,
         f.next_due_date,
         fac.id as faculty_id, fac.employee_id as faculty_code, fac.first_name as fac_first_name, fac.last_name as fac_last_name, fac.avatar as fac_avatar, fac.gender as fac_gender
         FROM users u
         LEFT JOIN institute_students s ON u.userable_type = 'institute_student' AND u.userable_id = s.id
         LEFT JOIN institute_academics a ON s.id = a.student_id
         LEFT JOIN institute_student_fee f ON a.id = f.academic_id
         LEFT JOIN faculty fac ON u.id = fac.user_id
         WHERE u.username = ?";

    let query_str_mysql = "SELECT u.id as user_id, u.full_name, u.username, u.role_id, u.status, u.avatar as user_avatar, u.password as user_password,
         s.id as student_id, s.student_id as student_code, s.first_name, s.middle_name, s.last_name, s.avatar as student_avatar, s.gender as student_gender,
         DATE_FORMAT(f.next_due_date, '%Y-%m-%d') as next_due_date,
         fac.id as faculty_id, fac.employee_id as faculty_code, fac.first_name as fac_first_name, fac.last_name as fac_last_name, fac.avatar as fac_avatar, fac.gender as fac_gender
         FROM users u
         LEFT JOIN institute_students s ON u.userable_type = 'institute_student' AND u.userable_id = s.id
         LEFT JOIN institute_academics a ON s.id = a.student_id
         LEFT JOIN institute_student_fee f ON a.id = f.academic_id
         LEFT JOIN faculty fac ON u.id = fac.user_id
         WHERE u.username = ?";

    let detected_pc_name = std::env::var("COMPUTERNAME").ok();
    let detected_pc_user = std::env::var("USERNAME").ok();
    let detected_ip = std::net::UdpSocket::bind("0.0.0.0:0")
        .ok()
        .and_then(|s| {
            s.connect("8.8.8.8:80").ok()?;
            Some(s.local_addr().ok()?.ip().to_string())
        });

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let row = sqlx::query(query_str)
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            let user_password: String = r.get("user_password");
            let valid = if user_password.starts_with("$2b$") || user_password.starts_with("$2a$") || user_password.starts_with("$2y$") {
                bcrypt::verify(&password_plain, &user_password).unwrap_or(false)
            } else {
                user_password == password_plain
            };
            if !valid {
                return Err("Invalid Login ID or Password".to_string());
            }

            let role_id: Option<i64> = r.get("role_id");
            let level = role_id.unwrap_or(0);
            if level != 2 && level != 4 {
                return Err("Login not allowed here. Only Students and Teachers are allowed.".to_string());
            }

            let status: Option<i64> = r.get("status");
            if status.unwrap_or(1) != 1 {
                return Err("Your account has been suspended.".to_string());
            }

            // Check block status (overdue)
            if level == 4 {
                let next_due_date: Option<String> = r.get("next_due_date");
                if let Some(ref due_str) = next_due_date {
                    if let Some(due_days) = parse_date_to_days_since_epoch(due_str) {
                        let current_days = get_current_days_since_epoch();
                        if due_days - current_days < 0 {
                            return Err("Your account has been suspended due to unpaid fees. Please contact administration.".to_string());
                        }
                    }
                }
            }

            let user_id_val: i64 = r.get("user_id");

            // Check daily lab time limit for students
            let (daily_limit, used_today, remaining_lab_seconds) = if level == 4 {
                let lab_hour: Option<String> = r.try_get("lab_hour").ok().flatten();
                let s_id_opt: Option<i64> = r.get("student_id");
                let course_id: Option<i64> = r.try_get("course_id").ok();
                let theory_id: Option<i64> = r.try_get("theory_id").ok();
                let practical_id: Option<i64> = r.try_get("practical_id").ok();
                let local_limit = resolve_local_lab_minutes(
                    &pool,
                    s_id_opt.unwrap_or(0),
                    course_id,
                    theory_id,
                    practical_id,
                    lab_hour.as_deref(),
                ).await;
                let current_pc = detected_pc_name.as_deref().unwrap_or("");
                let current_pc_user = detected_pc_user.as_deref().unwrap_or("");
                let local_active_pc = check_active_session_sqlite(&pool, user_id_val, current_pc, current_pc_user).await;
                if let Some(ref other_pc) = local_active_pc {
                    return Err(active_session_error(other_pc));
                }
                let closed_ids = close_same_pc_open_sessions_sqlite(&pool, user_id_val, current_pc, current_pc_user).await;
                let hub_cfg = { sync_state.lock().await.config.clone() };
                if hub_cfg.paired && !closed_ids.is_empty() {
                    for cid in closed_ids {
                        queue_login_history_row(&pool, cid, "update").await;
                    }
                }
                let local_used = get_local_used_minutes_today(&pool, user_id_val).await;
                let hub_usage = sync_client::fetch_hub_usage_today(
                    &hub_cfg,
                    user_id_val,
                    detected_pc_name.as_deref(),
                    detected_pc_user.as_deref(),
                ).await;
                let (used, limit_opt, active_pc, hub_rem_secs) = match hub_usage {
                    Some(hu) => {
                        if let Some(ref reason) = hu.schedule_blocked {
                            let pt = hu.practical_time.as_deref().unwrap_or("scheduled time");
                            let st = hu.server_time.as_deref().unwrap_or("");
                            if reason == "before" {
                                return Err(format!("PRACTICAL_NOT_STARTED|{}|{}", pt, st));
                            } else if reason == "ended" {
                                let end_t = hu.schedule_end_time.as_deref().unwrap_or("");
                                return Err(format!("PRACTICAL_WINDOW_ENDED|{}|{}|{}", pt, end_t, st));
                            }
                        }
                        (
                            local_used.max(hu.used_minutes),
                            hu.daily_lab_minutes,
                            hu.active_session_pc,
                            hu.remaining_seconds,
                        )
                    }
                    None => (local_used, local_limit, None, None),
                };
                if let Some(ref other_pc) = active_pc {
                    return Err(active_session_error(other_pc));
                }
                if let Some(limit) = limit_opt {
                    if used >= limit {
                        let bussiness_name: Option<String> = sqlx::query_scalar("SELECT bussiness_name FROM bussiness LIMIT 1")
                            .fetch_optional(&pool)
                            .await
                            .ok()
                            .flatten();
                        return Err(format!(
                            "PRACTICAL_SESSION_COMPLETED|{}|{}",
                            limit,
                            bussiness_name.unwrap_or_default()
                        ));
                    }
                }
                let rem = match (limit_opt, hub_rem_secs) {
                    (Some(limit), Some(hs)) => Some(hs.min((limit - used).max(0) * 60).max(0)),
                    (Some(limit), None) => Some((limit - used).max(0) * 60),
                    (None, _) => None,
                };
                (limit_opt, used, rem)
            } else {
                (None, 0, None)
            };

            // Ensure login_history exists and insert record
            let _ = sqlx::query(
                "CREATE TABLE IF NOT EXISTS login_history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    user_id INTEGER NOT NULL,
                    pc_name TEXT,
                    pc_user_name TEXT,
                    ip_address TEXT,
                    usage_minute INTEGER DEFAULT 0,
                    login_at TEXT,
                    logout_at TEXT,
                    created_at TEXT,
                    modified_at TEXT,
                    FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
                )"
            ).execute(&pool).await;

            close_same_pc_open_sessions_sqlite(
                &pool,
                user_id_val,
                detected_pc_name.as_deref().unwrap_or(""),
                detected_pc_user.as_deref().unwrap_or(""),
            ).await;

            let result = sqlx::query(
                "INSERT INTO login_history (user_id, pc_name, pc_user_name, ip_address, login_at, created_at, modified_at)
                 VALUES (?, ?, ?, ?, datetime('now'), datetime('now'), datetime('now'))"
            )
            .bind(user_id_val)
            .bind(&detected_pc_name)
            .bind(&detected_pc_user)
            .bind(&detected_ip)
            .execute(&pool).await;
            
            let login_history_id = result.ok().map(|res| res.last_insert_rowid());
            if let Some(lh_id) = login_history_id {
                let is_paired = { sync_state.lock().await.config.paired };
                if is_paired {
                    queue_login_history_row(&pool, lh_id, "insert").await;
                    let st = sync_state.inner().clone();
                    tokio::spawn(async move {
                        let _ = sync_client::run_sync_cycle(&st, None).await;
                    });
                }
            }

            if level == 4 {
                let s_id: Option<i64> = r.get("student_id");
                let s_code: Option<String> = r.get("student_code");
                let first_name: Option<String> = r.get("first_name");
                let middle_name: Option<String> = r.get("middle_name");
                let last_name: Option<String> = r.get("last_name");
                let s_avatar: Option<String> = r.get("student_avatar");
                let u_avatar: Option<String> = r.get("user_avatar");
                let s_gender: Option<String> = r.get("student_gender");
 
                let student_id_val = s_id.unwrap_or(user_id_val);
                let student_code_val = s_code.unwrap_or_else(|| login_id.clone());
                let first_name_val = first_name.unwrap_or_else(|| r.get::<String, _>("full_name"));
                let last_name_val = last_name.unwrap_or_default();
                let avatar_val = load_avatar_as_base64(s_avatar.or(u_avatar));
                let gender_val = s_gender.unwrap_or_else(|| "Male".to_string());
 
                Ok(serde_json::json!({
                    "id": student_id_val,
                    "user_id": user_id_val,
                    "student_code": student_code_val,
                    "first_name": first_name_val,
                    "middle_name": middle_name,
                    "last_name": last_name_val,
                    "avatar": avatar_val,
                    "gender": gender_val,
                    "login_id": login_id,
                    "role_id": 4,
                    "login_history_id": login_history_id,
                    "daily_lab_minutes": daily_limit,
                    "used_today_minutes": used_today,
                    "remaining_lab_seconds": remaining_lab_seconds
                }))
            } else {
                let full_name: String = r.get("full_name");
                let u_avatar: Option<String> = r.get("user_avatar");
                
                let faculty_id: Option<i64> = r.get("faculty_id");
                let faculty_code: Option<String> = r.get("faculty_code");
                let fac_first_name: Option<String> = r.get("fac_first_name");
                let fac_last_name: Option<String> = r.get("fac_last_name");
                let fac_avatar: Option<String> = r.get("fac_avatar");
                let fac_gender: Option<String> = r.get("fac_gender");

                let display_id = faculty_id.unwrap_or(user_id_val);
                let display_code = faculty_code.unwrap_or_else(|| "Teacher".to_string());
                let display_first = fac_first_name.unwrap_or_else(|| full_name.clone());
                let display_last = fac_last_name.unwrap_or_default();
                let display_avatar = load_avatar_as_base64(fac_avatar.or(u_avatar));
                let display_gender = fac_gender.unwrap_or_else(|| guess_gender_from_name(&full_name));
 
                Ok(serde_json::json!({
                    "id": display_id,
                    "student_code": display_code,
                    "first_name": display_first,
                    "middle_name": serde_json::Value::Null,
                    "last_name": display_last,
                    "avatar": display_avatar,
                    "gender": display_gender,
                    "login_id": login_id,
                    "role_id": 2,
                    "login_history_id": login_history_id
                }))
            }
        } else {
            Err("Invalid Login ID or Password".to_string())
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let row = sqlx::query(query_str_mysql)
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            let user_password: String = r.get("user_password");
            let valid = if user_password.starts_with("$2b$") || user_password.starts_with("$2a$") || user_password.starts_with("$2y$") {
                bcrypt::verify(&password_plain, &user_password).unwrap_or(false)
            } else {
                user_password == password_plain
            };
            if !valid {
                return Err("Invalid Login ID or Password".to_string());
            }

            let level = r.try_get::<i64, _>("role_id")
                .or_else(|_| r.try_get::<i32, _>("role_id").map(|v| v as i64))
                .or_else(|_| r.try_get::<Option<i64>, _>("role_id").map(|v| v.unwrap_or(0)))
                .or_else(|_| r.try_get::<Option<i32>, _>("role_id").map(|v| v.unwrap_or(0) as i64))
                .unwrap_or(0);

            if level != 2 && level != 4 {
                return Err("Login not allowed here. Only Students and Teachers are allowed.".to_string());
            }

            let status_val = r.try_get::<i64, _>("status")
                .or_else(|_| r.try_get::<i32, _>("status").map(|v| v as i64))
                .or_else(|_| r.try_get::<Option<i64>, _>("status").map(|v| v.unwrap_or(1)))
                .or_else(|_| r.try_get::<Option<i32>, _>("status").map(|v| v.unwrap_or(1) as i64))
                .unwrap_or(1);

            if status_val != 1 {
                return Err("Your account has been suspended.".to_string());
            }

            // Check block status (overdue)
            if level == 4 {
                let next_due_date: Option<String> = r.try_get("next_due_date").unwrap_or(None);
                if let Some(ref due_str) = next_due_date {
                    if let Some(due_days) = parse_date_to_days_since_epoch(due_str) {
                        let current_days = get_current_days_since_epoch();
                        if due_days - current_days < 0 {
                            return Err("Your account has been suspended due to unpaid fees. Please contact administration.".to_string());
                        }
                    }
                }
            }

            let user_id_val = r.try_get::<i64, _>("user_id")
                .or_else(|_| r.try_get::<i32, _>("user_id").map(|v| v as i64))
                .unwrap_or(0);

            if level == 4 {
                if let Some(ref other_pc) = check_active_session_mysql(
                    &pool,
                    user_id_val,
                    detected_pc_name.as_deref().unwrap_or(""),
                    detected_pc_user.as_deref().unwrap_or(""),
                ).await {
                    return Err(active_session_error(other_pc));
                }
            }

            // Ensure login_history exists and insert record
            let _ = sqlx::query(
                "CREATE TABLE IF NOT EXISTS login_history (
                    id INT AUTO_INCREMENT PRIMARY KEY,
                    user_id INT NOT NULL,
                    pc_name VARCHAR(255),
                    pc_user_name VARCHAR(255),
                    ip_address VARCHAR(50),
                    usage_minute INT DEFAULT 0,
                    login_at TIMESTAMP NULL,
                    logout_at TIMESTAMP NULL,
                    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                    modified_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
                    FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
                )"
            ).execute(&pool).await;

            close_same_pc_open_sessions_mysql(
                &pool,
                user_id_val,
                detected_pc_name.as_deref().unwrap_or(""),
                detected_pc_user.as_deref().unwrap_or(""),
            ).await;

            let result = sqlx::query(
                "INSERT INTO login_history (user_id, pc_name, pc_user_name, ip_address, login_at, created_at, modified_at)
                 VALUES (?, ?, ?, ?, NOW(), NOW(), NOW())"
            )
            .bind(user_id_val)
            .bind(&detected_pc_name)
            .bind(&detected_pc_user)
            .bind(&detected_ip)
            .execute(&pool).await;
            
            let login_history_id = result.ok().map(|res| res.last_insert_id() as i64);

            if level == 4 {
                let s_id: Option<i64> = r.try_get("student_id").unwrap_or(None);
                let s_code: Option<String> = r.try_get("student_code").unwrap_or(None);
                let first_name: Option<String> = r.try_get("first_name").unwrap_or(None);
                let middle_name: Option<String> = r.try_get("middle_name").unwrap_or(None);
                let last_name: Option<String> = r.try_get("last_name").unwrap_or(None);
                let s_avatar: Option<String> = r.try_get("student_avatar").unwrap_or(None);
                let u_avatar: Option<String> = r.try_get("user_avatar").unwrap_or(None);
                let s_gender: Option<String> = r.try_get("student_gender").unwrap_or(None);

                let student_id_val = s_id.unwrap_or(user_id_val);
                let student_code_val = s_code.unwrap_or_else(|| login_id.clone());
                let first_name_val = first_name.unwrap_or_else(|| r.get::<String, _>("full_name"));
                let last_name_val = last_name.unwrap_or_default();
                let avatar_val = load_avatar_as_base64(s_avatar.or(u_avatar));
                let gender_val = s_gender.unwrap_or_else(|| "Male".to_string());

                Ok(serde_json::json!({
                    "id": student_id_val,
                    "student_code": student_code_val,
                    "first_name": first_name_val,
                    "middle_name": middle_name,
                    "last_name": last_name_val,
                    "avatar": avatar_val,
                    "gender": gender_val,
                    "login_id": login_id,
                    "role_id": 4,
                    "login_history_id": login_history_id
                }))
            } else {
                let full_name: String = r.get("full_name");
                let u_avatar: Option<String> = r.try_get("user_avatar").unwrap_or(None);
                
                let faculty_id: Option<i64> = r.try_get("faculty_id").ok();
                let faculty_code: Option<String> = r.try_get("faculty_code").ok();
                let fac_first_name: Option<String> = r.try_get("fac_first_name").ok();
                let fac_last_name: Option<String> = r.try_get("fac_last_name").ok();
                let fac_avatar: Option<String> = r.try_get("fac_avatar").ok();
                let fac_gender: Option<String> = r.try_get("fac_gender").ok();

                let display_id = faculty_id.unwrap_or(user_id_val);
                let display_code = faculty_code.unwrap_or_else(|| "Teacher".to_string());
                let display_first = fac_first_name.unwrap_or(full_name.clone());
                let display_last = fac_last_name.unwrap_or_default();
                let display_avatar = load_avatar_as_base64(fac_avatar.or(u_avatar));
                let display_gender = fac_gender.unwrap_or_else(|| guess_gender_from_name(&full_name));

                Ok(serde_json::json!({
                    "id": display_id,
                    "student_code": display_code,
                    "first_name": display_first,
                    "middle_name": serde_json::Value::Null,
                    "last_name": display_last,
                    "avatar": display_avatar,
                    "gender": display_gender,
                    "login_id": login_id,
                    "role_id": 2,
                    "login_history_id": login_history_id
                }))
            }
        } else {
            Err("Invalid Login ID or Password".to_string())
        }
    }
}

#[tauri::command]
async fn change_student_password(
    db_type: String,
    db_path: String,
    login_id: String,
    current_password: String,
    new_password: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<String, String> {
    if new_password.trim().is_empty() {
        return Err("New password cannot be empty".to_string());
    }

    let hashed_new = bcrypt::hash(&new_password, bcrypt::DEFAULT_COST)
        .map_err(|e| format!("Failed to hash password: {}", e))?;

    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        use sqlx::Row;

        let user_row = sqlx::query("SELECT id, password FROM users WHERE username = ?")
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        let Some(ur) = user_row else {
            return Err("Account not found".to_string());
        };

        let stored_pw: String = ur.get("password");
        let valid = if stored_pw.starts_with("$2b$") || stored_pw.starts_with("$2a$") || stored_pw.starts_with("$2y$") {
            bcrypt::verify(&current_password, &stored_pw).unwrap_or(false)
        } else {
            stored_pw == current_password
        };

        if !valid {
            return Err("Current password is incorrect".to_string());
        }

        sqlx::query("UPDATE users SET password = ?, modified_at = datetime('now','localtime') WHERE username = ?")
            .bind(&hashed_new)
            .bind(&login_id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to update password: {}", e))?;

        let _ = sqlx::query("UPDATE institute_student_account SET password = ?, modified_at = datetime('now','localtime') WHERE login_id = ?")
            .bind(&new_password)
            .bind(&login_id)
            .execute(&pool)
            .await;

        let is_paired = { sync_state.lock().await.config.paired };
        if is_paired {
            if let Ok(Some(acc_row)) = sqlx::query("SELECT id, student_id, login_id, sync_uid FROM institute_student_account WHERE login_id = ?")
                .bind(&login_id)
                .fetch_optional(&pool)
                .await
            {
                let acc_id: i64 = acc_row.try_get("id").unwrap_or(0);
                let student_id: i64 = acc_row.try_get("student_id").unwrap_or(0);
                let sync_uid: String = acc_row
                    .try_get::<Option<String>, _>("sync_uid")
                    .ok()
                    .flatten()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format!("isa_{}", acc_id));
                let _ = sync_client::queue_cims_outbox(
                    &pool,
                    "institute_student_account",
                    &sync_uid,
                    "upsert",
                    &serde_json::json!({
                        "student_id": student_id,
                        "login_id": login_id,
                        "password": new_password,
                    }),
                )
                .await;
            }
        }

        Ok("Password changed successfully".to_string())
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        use sqlx::Row;

        let user_row = sqlx::query("SELECT id, password FROM users WHERE username = ?")
            .bind(&login_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Database error: {}", e))?;

        let Some(ur) = user_row else {
            return Err("Account not found".to_string());
        };

        let stored_pw: String = ur.get("password");
        let valid = if stored_pw.starts_with("$2b$") || stored_pw.starts_with("$2a$") || stored_pw.starts_with("$2y$") {
            bcrypt::verify(&current_password, &stored_pw).unwrap_or(false)
        } else {
            stored_pw == current_password
        };

        if !valid {
            return Err("Current password is incorrect".to_string());
        }

        sqlx::query("UPDATE users SET password = ?, modified_at = NOW() WHERE username = ?")
            .bind(&hashed_new)
            .bind(&login_id)
            .execute(&pool)
            .await
            .map_err(|e| format!("Failed to update password: {}", e))?;

        let _ = sqlx::query("UPDATE institute_student_account SET password = ?, modified_at = NOW() WHERE login_id = ?")
            .bind(&new_password)
            .bind(&login_id)
            .execute(&pool)
            .await;

        Ok("Password changed successfully".to_string())
    }
}

#[tauri::command]
async fn get_student_profile(
    db_type: String,
    db_path: String,
    student_id: i64,
) -> Result<serde_json::Value, String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        
        let has_course_name = {
            let cols: Vec<(String,)> = sqlx::query_as("SELECT name FROM pragma_table_info('courses') WHERE name = 'course_name'")
                .fetch_all(&pool)
                .await
                .unwrap_or_default();
            !cols.is_empty()
        };

        let sql = if has_course_name {
            "SELECT s.id, s.student_id, s.first_name, s.middle_name, s.last_name, s.dob, s.gender,
                    s.father_name, s.mother_name, s.phone, s.whatsapp, s.aadhar_no, s.address, s.pincode,
                    s.avatar, a.register_date, a.lab_hour, c.course_name
             FROM institute_students s
             LEFT JOIN institute_academics a ON s.id = a.student_id
             LEFT JOIN courses c ON a.course_id = c.id
             WHERE s.id = ?"
        } else {
            "SELECT s.id, s.student_id, s.first_name, s.middle_name, s.last_name, s.dob, s.gender,
                    s.father_name, s.mother_name, s.phone, s.whatsapp, s.aadhar_no, s.address, s.pincode,
                    s.avatar, a.register_date, a.lab_hour, c.title as course_name
             FROM institute_students s
             LEFT JOIN institute_academics a ON s.id = a.student_id
             LEFT JOIN courses c ON a.course_id = c.id
             WHERE s.id = ?"
        };

        let row = sqlx::query(sql)
            .bind(student_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Failed to fetch student profile: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            Ok(serde_json::json!({
                "id": r.get::<i64, _>("id"),
                "student_code": r.get::<String, _>("student_id"),
                "first_name": r.get::<String, _>("first_name"),
                "middle_name": r.get::<Option<String>, _>("middle_name"),
                "last_name": r.get::<String, _>("last_name"),
                "dob": r.get::<Option<String>, _>("dob"),
                "gender": r.get::<Option<String>, _>("gender"),
                "father_name": r.get::<Option<String>, _>("father_name"),
                "mother_name": r.get::<Option<String>, _>("mother_name"),
                "phone": r.get::<Option<String>, _>("phone"),
                "whatsapp": r.get::<Option<String>, _>("whatsapp"),
                "aadhar_no": r.get::<Option<String>, _>("aadhar_no"),
                "address": r.get::<Option<String>, _>("address"),
                "pincode": r.get::<Option<String>, _>("pincode"),
                "register_date": r.get::<Option<String>, _>("register_date"),
                "lab_hour": r.get::<Option<String>, _>("lab_hour"),
                "course_name": r.get::<Option<String>, _>("course_name"),
                "avatar": load_avatar_as_base64(r.get::<Option<String>, _>("avatar"))
            }))
        } else {
            Err("Student not found".to_string())
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;

        let has_course_name = {
            let cols: Vec<(String,)> = sqlx::query_as("SELECT COLUMN_NAME FROM INFORMATION_SCHEMA.COLUMNS WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'courses' AND COLUMN_NAME = 'course_name'")
                .fetch_all(&pool)
                .await
                .unwrap_or_default();
            !cols.is_empty()
        };

        let sql = if has_course_name {
            "SELECT s.id, s.student_id, s.first_name, s.middle_name, s.last_name,
                    DATE_FORMAT(s.dob, '%Y-%m-%d') as dob, s.gender,
                    s.father_name, s.mother_name, s.phone, s.whatsapp, s.aadhar_no, s.address, s.pincode,
                    s.avatar, DATE_FORMAT(a.register_date, '%Y-%m-%d') as register_date, a.lab_hour, c.course_name
             FROM institute_students s
             LEFT JOIN institute_academics a ON s.id = a.student_id
             LEFT JOIN courses c ON a.course_id = c.id
             WHERE s.id = ?"
        } else {
            "SELECT s.id, s.student_id, s.first_name, s.middle_name, s.last_name,
                    DATE_FORMAT(s.dob, '%Y-%m-%d') as dob, s.gender,
                    s.father_name, s.mother_name, s.phone, s.whatsapp, s.aadhar_no, s.address, s.pincode,
                    s.avatar, DATE_FORMAT(a.register_date, '%Y-%m-%d') as register_date, a.lab_hour, c.title as course_name
             FROM institute_students s
             LEFT JOIN institute_academics a ON s.id = a.student_id
             LEFT JOIN courses c ON a.course_id = c.id
             WHERE s.id = ?"
        };

        let row = sqlx::query(sql)
            .bind(student_id)
            .fetch_optional(&pool)
            .await
            .map_err(|e| format!("Failed to fetch student profile: {}", e))?;

        if let Some(r) = row {
            use sqlx::Row;
            Ok(serde_json::json!({
                "id": r.get::<i64, _>("id"),
                "student_code": r.get::<String, _>("student_id"),
                "first_name": r.get::<String, _>("first_name"),
                "middle_name": r.get::<Option<String>, _>("middle_name"),
                "last_name": r.get::<String, _>("last_name"),
                "dob": r.get::<Option<String>, _>("dob"),
                "gender": r.get::<Option<String>, _>("gender"),
                "father_name": r.get::<Option<String>, _>("father_name"),
                "mother_name": r.get::<Option<String>, _>("mother_name"),
                "phone": r.get::<Option<String>, _>("phone"),
                "whatsapp": r.get::<Option<String>, _>("whatsapp"),
                "aadhar_no": r.get::<Option<String>, _>("aadhar_no"),
                "address": r.get::<Option<String>, _>("address"),
                "pincode": r.get::<Option<String>, _>("pincode"),
                "register_date": r.get::<Option<String>, _>("register_date"),
                "lab_hour": r.get::<Option<String>, _>("lab_hour"),
                "course_name": r.get::<Option<String>, _>("course_name"),
                "avatar": load_avatar_as_base64(r.get::<Option<String>, _>("avatar"))
            }))
        } else {
            Err("Student not found".to_string())
        }
    }
}

#[tauri::command]
async fn get_student_fee_details(
    db_type: String,
    db_path: String,
    student_id: i64,
) -> Result<serde_json::Value, String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        
        let fee_row = sqlx::query(
            "SELECT f.total_fees, f.regular_fee, f.discount_value, f.next_due_date, f.payment_schedule
             FROM institute_student_fee f
             JOIN institute_academics a ON f.academic_id = a.id
             WHERE a.student_id = ?"
        )
        .bind(student_id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| format!("Failed to fetch fee details: {}", e))?;

        let payment_rows = sqlx::query(
            "SELECT amount, payment_date, payment_mode, reference_no, receipt_no, period_from, period_to
             FROM institute_payments
             WHERE student_id = ?
             ORDER BY id DESC"
        )
        .bind(student_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch payments: {}", e))?;


        let mut payments = Vec::new();
        let mut total_paid: f64 = 0.0;
        for r in payment_rows {
            use sqlx::Row;
            let amt: f64 = r.get("amount");
            total_paid += amt;
            payments.push(serde_json::json!({
                "amount": amt,
                "payment_date": r.get::<String, _>("payment_date"),
                "payment_mode": r.get::<String, _>("payment_mode"),
                "reference_no": r.get::<Option<String>, _>("reference_no"),
                "receipt_no": r.get::<Option<String>, _>("receipt_no"),
                "period_from": r.try_get::<Option<String>, _>("period_from").ok().flatten(),
                "period_to": r.try_get::<Option<String>, _>("period_to").ok().flatten()
            }));
        }

        let fee_summary = if let Some(f) = fee_row {
            use sqlx::Row;
            let total_fees: f64 = f.get("total_fees");
            let regular_fee: f64 = f.get("regular_fee");
            let discount_value: f64 = f.get("discount_value");
            let next_due_date: Option<String> = f.get("next_due_date");
            let payment_schedule: Option<String> = f.get("payment_schedule");

            serde_json::json!({
                "total_fees": total_fees,
                "regular_fee": regular_fee,
                "discount_value": discount_value,
                "next_due_date": next_due_date,
                "payment_schedule": payment_schedule,
                "total_paid": total_paid,
                "remaining_balance": total_fees - total_paid
            })
        } else {
            serde_json::json!({
                "total_fees": 0.0,
                "regular_fee": 0.0,
                "discount_value": 0.0,
                "next_due_date": null,
                "payment_schedule": null,
                "total_paid": total_paid,
                "remaining_balance": 0.0 - total_paid
            })
        };

        Ok(serde_json::json!({
            "summary": fee_summary,
            "payments": payments
        }))
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        
        let fee_row = sqlx::query(
            "SELECT CAST(f.total_fees AS DOUBLE) as total_fees, 
                    CAST(f.regular_fee AS DOUBLE) as regular_fee, 
                    CAST(f.discount_value AS DOUBLE) as discount_value, 
                    DATE_FORMAT(f.next_due_date, '%Y-%m-%d') as next_due_date, f.payment_schedule
             FROM institute_student_fee f
             JOIN institute_academics a ON f.academic_id = a.id
             WHERE a.student_id = ?"
        )
        .bind(student_id)
        .fetch_optional(&pool)
        .await
        .map_err(|e| format!("Failed to fetch fee details: {}", e))?;

        let payment_rows = sqlx::query(
            "SELECT CAST(amount AS DOUBLE) as amount, 
                    DATE_FORMAT(payment_date, '%Y-%m-%d') as payment_date, 
                    payment_mode, reference_no, receipt_no, period_from, period_to
             FROM institute_payments
             WHERE student_id = ?
             ORDER BY id DESC"
        )
        .bind(student_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Failed to fetch payments: {}", e))?;


        let mut payments = Vec::new();
        let mut total_paid: f64 = 0.0;
        for r in payment_rows {
            use sqlx::Row;
            let amt: f64 = r.get("amount");
            total_paid += amt;
            payments.push(serde_json::json!({
                "amount": amt,
                "payment_date": r.get::<String, _>("payment_date"),
                "payment_mode": r.get::<String, _>("payment_mode"),
                "reference_no": r.get::<Option<String>, _>("reference_no"),
                "receipt_no": r.get::<Option<String>, _>("receipt_no"),
                "period_from": r.try_get::<Option<String>, _>("period_from").ok().flatten(),
                "period_to": r.try_get::<Option<String>, _>("period_to").ok().flatten()
            }));
        }

        let fee_summary = if let Some(f) = fee_row {
            use sqlx::Row;
            let total_fees: f64 = f.get("total_fees");
            let regular_fee: f64 = f.get("regular_fee");
            let discount_value: f64 = f.get("discount_value");
            let next_due_date: Option<String> = f.get("next_due_date");
            let payment_schedule: Option<String> = f.get("payment_schedule");

            serde_json::json!({
                "total_fees": total_fees,
                "regular_fee": regular_fee,
                "discount_value": discount_value,
                "next_due_date": next_due_date,
                "payment_schedule": payment_schedule,
                "total_paid": total_paid,
                "remaining_balance": total_fees - total_paid
            })
        } else {
            serde_json::json!({
                "total_fees": 0.0,
                "regular_fee": 0.0,
                "discount_value": 0.0,
                "next_due_date": null,
                "payment_schedule": null,
                "total_paid": total_paid,
                "remaining_balance": 0.0 - total_paid
            })
        };

        Ok(serde_json::json!({
            "summary": fee_summary,
            "payments": payments
        }))
    }
}

#[tauri::command]
async fn logout(
    db_type: String,
    db_path: String,
    login_history_id: i64,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let _ = sqlx::query(
            "UPDATE login_history
             SET logout_at = datetime('now'),
                 usage_minute = CAST(ROUND((julianday(datetime('now')) - julianday(login_at)) * 24.0 * 60.0) AS INTEGER),
                 modified_at = datetime('now')
             WHERE id = ?"
        )
        .bind(login_history_id)
        .execute(&pool)
        .await;
        let is_paired = { sync_state.lock().await.config.paired };
        if is_paired {
            queue_login_history_row(&pool, login_history_id, "update").await;
            let st = sync_state.inner().clone();
            tokio::spawn(async move {
                let _ = sync_client::run_sync_cycle(&st, None).await;
            });
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let _ = sqlx::query(
            "UPDATE login_history
             SET logout_at = NOW(),
                 usage_minute = TIMESTAMPDIFF(MINUTE, login_at, NOW()),
                 modified_at = NOW()
             WHERE id = ?"
        )
        .bind(login_history_id)
        .execute(&pool)
        .await;
    }
    Ok(())
}

#[tauri::command]
async fn heartbeat_lab_usage(
    db_type: String,
    db_path: String,
    login_history_id: i64,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<(), String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let _ = sqlx::query(
            "UPDATE login_history
             SET usage_minute = MAX(0, CAST(ROUND((julianday(datetime('now')) - julianday(login_at)) * 24.0 * 60.0) AS INTEGER)),
                 modified_at = datetime('now')
             WHERE id = ?"
        )
        .bind(login_history_id)
        .execute(&pool)
        .await;
        let is_paired = { sync_state.lock().await.config.paired };
        if is_paired {
            queue_login_history_row(&pool, login_history_id, "update").await;
            let st = sync_state.inner().clone();
            tokio::spawn(async move {
                let _ = sync_client::run_sync_cycle(&st, None).await;
            });
        }
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let _ = sqlx::query(
            "UPDATE login_history
             SET usage_minute = GREATEST(0, TIMESTAMPDIFF(MINUTE, login_at, NOW())),
                 modified_at = NOW()
             WHERE id = ?"
        )
        .bind(login_history_id)
        .execute(&pool)
        .await;
    }
    Ok(())
}

#[tauri::command]
async fn test_hub_connection(hub_url: String) -> Result<serde_json::Value, String> {
    sync_client::test_hub_ping(&hub_url).await
}

#[tauri::command]
async fn pair_with_hub(
    hub_url: String,
    shop_code: String,
    machine_hash: String,
    device_name: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
    app_handle: tauri::AppHandle,
) -> Result<sync_client::CimsHubConfig, String> {
    let cfg = sync_client::pair_and_bootstrap(
        &hub_url,
        &shop_code,
        &machine_hash,
        &device_name,
        sync_state.inner(),
    )
    .await?;
    sync_client::spawn_background_sync(sync_state.inner().clone(), app_handle);
    Ok(cfg)
}

#[tauri::command]
async fn get_hub_sync_status(
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<sync_client::CimsHubConfig, String> {
    let s = sync_state.lock().await;
    Ok(s.config.clone())
}

#[tauri::command]
async fn trigger_cims_sync(
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    sync_client::run_sync_cycle(sync_state.inner(), Some(&app_handle)).await
}

#[tauri::command]
async fn enforce_topmost_lock(app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    kiosk_lock::set_timer_strip_topmost(&app_handle, false);
    if let Some(bar) = app_handle.get_webview_window("timer-bar") {
        let _ = bar.hide();
    }
    kiosk_lock::set_taskbar_visible(false);
    if let Some(window) = app_handle.get_webview_window("main") {
        let _ = window.set_always_on_top(true);
        let _ = window.set_fullscreen(true);
        let _ = window.show();
        let _ = window.set_focus();
    }
    kiosk_lock::set_kiosk_lock(app_handle, true)
}

#[tauri::command]
fn minimize_to_timer_strip(app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    kiosk_lock::set_taskbar_visible(true);
    if let Some(main_win) = app_handle.get_webview_window("main") {
        let _ = main_win.hide();
    }
    if let Some(bar) = app_handle.get_webview_window("timer-bar") {
        if let Ok(Some(mon)) = bar.primary_monitor() {
            let scale = mon.scale_factor();
            let sw = (mon.size().width as f64 / scale) as i32;
            let sh = (mon.size().height as f64 / scale) as i32;
            let x = (sw - 410).max(0);
            let y = (sh - 33).max(0);
            let _ = bar.set_position(tauri::LogicalPosition::new(x, y));
        }
        let _ = bar.set_always_on_top(true);
        let _ = bar.set_skip_taskbar(true);
        let _ = bar.show();
    }
    kiosk_lock::set_timer_strip_topmost(&app_handle, true);
    Ok(())
}

#[tauri::command]
fn restore_from_timer_strip(app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    kiosk_lock::set_timer_strip_topmost(&app_handle, false);
    if let Some(bar) = app_handle.get_webview_window("timer-bar") {
        let _ = bar.hide();
    }
    kiosk_lock::set_taskbar_visible(false);
    if let Some(main_win) = app_handle.get_webview_window("main") {
        let _ = main_win.set_skip_taskbar(true);
        let _ = main_win.set_fullscreen(true);
        let _ = main_win.show();
        let _ = main_win.set_focus();
    }
    Ok(())
}

#[tauri::command]
async fn verify_exit_password(
    password: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<bool, String> {
    let expected = {
        let s = sync_state.lock().await;
        let pw = s.config.exit_password.trim();
        if pw.is_empty() {
            "EXIT".to_string()
        } else {
            pw.to_string()
        }
    };
    Ok(password == expected)
}

#[tauri::command]
async fn get_tech_vocabulary(
    db_type: Option<String>,
    db_path: Option<String>,
    search: Option<String>,
    category: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<serde_json::Value, String> {
    let q = search.as_deref().unwrap_or("").trim().to_string();
    let cat = category.as_deref().unwrap_or("").trim().to_string();
    let lim = limit.unwrap_or(40).clamp(1, 100);
    let off = offset.unwrap_or(0).max(0);

    let hub_cfg = { sync_state.lock().await.config.clone() };
    if hub_cfg.paired {
        if let Ok(res) = sync_client::fetch_hub_vocabulary(&hub_cfg, &q, &cat, lim, off).await {
            return Ok(res);
        }
    }

    // Direct local SQLite fallback (e.g. Same-PC Auto Configure)
    if db_type.as_deref() == Some("sqlite") {
        if let Some(path) = db_path.as_deref().filter(|p| !p.trim().is_empty()) {
            use sqlx::Row;
            let pool = connect_sqlite(path).await?;
            let has_table: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='tech_vocabulary'",
            )
            .fetch_one(&pool)
            .await
            .unwrap_or(0);
            if has_table == 0 {
                return Ok(serde_json::json!({ "total": 0, "items": [], "categories": [] }));
            }

            let like_pat = format!("%{}%", q);
            let has_search = !q.is_empty();
            let has_cat = !cat.is_empty() && cat != "All";

            let total: i64 = match (has_search, has_cat) {
                (false, false) => sqlx::query_scalar("SELECT COUNT(*) FROM tech_vocabulary")
                    .fetch_one(&pool)
                    .await
                    .unwrap_or(0),
                (true, false) => sqlx::query_scalar(
                    "SELECT COUNT(*) FROM tech_vocabulary WHERE word LIKE ? OR hindi_meaning LIKE ? OR description_en LIKE ? OR category LIKE ?",
                )
                .bind(&like_pat).bind(&like_pat).bind(&like_pat).bind(&like_pat)
                .fetch_one(&pool)
                .await
                .unwrap_or(0),
                (false, true) => sqlx::query_scalar("SELECT COUNT(*) FROM tech_vocabulary WHERE category = ?")
                    .bind(&cat)
                    .fetch_one(&pool)
                    .await
                    .unwrap_or(0),
                (true, true) => sqlx::query_scalar(
                    "SELECT COUNT(*) FROM tech_vocabulary WHERE category = ? AND (word LIKE ? OR hindi_meaning LIKE ? OR description_en LIKE ?)",
                )
                .bind(&cat).bind(&like_pat).bind(&like_pat).bind(&like_pat)
                .fetch_one(&pool)
                .await
                .unwrap_or(0),
            };

            let rows = match (has_search, has_cat) {
                (false, false) => sqlx::query(
                    "SELECT id, word, COALESCE(hindi_meaning,'') AS hindi_meaning, COALESCE(description_en,'') AS description_en, COALESCE(description_hi,'') AS description_hi, COALESCE(category,'') AS category FROM tech_vocabulary ORDER BY word ASC LIMIT ? OFFSET ?",
                ).bind(lim).bind(off).fetch_all(&pool).await.map_err(|e| e.to_string())?,
                (true, false) => sqlx::query(
                    "SELECT id, word, COALESCE(hindi_meaning,'') AS hindi_meaning, COALESCE(description_en,'') AS description_en, COALESCE(description_hi,'') AS description_hi, COALESCE(category,'') AS category FROM tech_vocabulary WHERE word LIKE ? OR hindi_meaning LIKE ? OR description_en LIKE ? OR category LIKE ? ORDER BY word ASC LIMIT ? OFFSET ?",
                ).bind(&like_pat).bind(&like_pat).bind(&like_pat).bind(&like_pat).bind(lim).bind(off).fetch_all(&pool).await.map_err(|e| e.to_string())?,
                (false, true) => sqlx::query(
                    "SELECT id, word, COALESCE(hindi_meaning,'') AS hindi_meaning, COALESCE(description_en,'') AS description_en, COALESCE(description_hi,'') AS description_hi, COALESCE(category,'') AS category FROM tech_vocabulary WHERE category = ? ORDER BY word ASC LIMIT ? OFFSET ?",
                ).bind(&cat).bind(lim).bind(off).fetch_all(&pool).await.map_err(|e| e.to_string())?,
                (true, true) => sqlx::query(
                    "SELECT id, word, COALESCE(hindi_meaning,'') AS hindi_meaning, COALESCE(description_en,'') AS description_en, COALESCE(description_hi,'') AS description_hi, COALESCE(category,'') AS category FROM tech_vocabulary WHERE category = ? AND (word LIKE ? OR hindi_meaning LIKE ? OR description_en LIKE ?) ORDER BY word ASC LIMIT ? OFFSET ?",
                ).bind(&cat).bind(&like_pat).bind(&like_pat).bind(&like_pat).bind(lim).bind(off).fetch_all(&pool).await.map_err(|e| e.to_string())?,
            };

            let items: Vec<serde_json::Value> = rows.into_iter().map(|r| serde_json::json!({
                "id": r.try_get::<i64, _>("id").unwrap_or(0),
                "word": r.try_get::<String, _>("word").unwrap_or_default(),
                "hindi_meaning": r.try_get::<String, _>("hindi_meaning").unwrap_or_default(),
                "description_en": r.try_get::<String, _>("description_en").unwrap_or_default(),
                "description_hi": r.try_get::<String, _>("description_hi").unwrap_or_default(),
                "category": r.try_get::<String, _>("category").unwrap_or_default(),
            })).collect();

            let categories: Vec<String> = sqlx::query_scalar(
                "SELECT DISTINCT COALESCE(category,'') FROM tech_vocabulary WHERE COALESCE(category,'') != '' ORDER BY category ASC",
            ).fetch_all(&pool).await.unwrap_or_default();

            return Ok(serde_json::json!({
                "total": total,
                "items": items,
                "categories": categories,
            }));
        }
    }

    Err("Tech Vocabulary requires IMS Hub connection or local IMS database.".to_string())
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct SharedDbConfig {
    engine_mode: String,
    db_type: String,
    hub_mode: bool,
    hub_url: String,
    shop_code: String,
    sqlite_path: String,
    mysql_host: String,
    mysql_port: String,
    mysql_user: String,
    mysql_pass: String,
    mysql_db: String,
    ws_host: String,
    ws_port: String,
}

fn shared_db_config_path() -> PathBuf {
    sync_client::default_cims_db_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("shared_db_config.json")
}

#[tauri::command]
fn save_shared_db_config(config: SharedDbConfig) -> Result<(), String> {
    let path = shared_db_config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let raw = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    fs::write(path, raw).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_shared_db_config() -> Option<SharedDbConfig> {
    let path = shared_db_config_path();
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(cfg) = serde_json::from_str::<SharedDbConfig>(&raw) {
            return Some(cfg);
        }
    }
    let hub = sync_client::load_hub_config();
    if hub.paired && !hub.db_path.trim().is_empty() {
        let ws_host = hub
            .hub_url
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .split(':')
            .next()
            .unwrap_or("127.0.0.1")
            .to_string();
        return Some(SharedDbConfig {
            engine_mode: "hub".to_string(),
            db_type: "sqlite".to_string(),
            hub_mode: true,
            hub_url: hub.hub_url,
            shop_code: hub.shop_code,
            sqlite_path: hub.db_path,
            mysql_host: String::new(),
            mysql_port: "3306".to_string(),
            mysql_user: String::new(),
            mysql_pass: String::new(),
            mysql_db: String::new(),
            ws_host,
            ws_port: "9001".to_string(),
        });
    }
    None
}

/// Central-MySQL mode: all PCs read/write the shared MySQL directly, so the hub
/// SQLite replication loop (outbox push / pull) must not run. SQLite-only sync.
pub(crate) fn configured_db_type_is_sqlite() -> bool {
    match get_shared_db_config() {
        Some(cfg) => cfg.db_type.trim().eq_ignore_ascii_case("sqlite"),
        None => true,
    }
}

fn parse_ims_db_config_json(
    json: &serde_json::Value,
    config_path: &std::path::Path,
) -> Option<serde_json::Value> {
    let db_type = json
        .get("db_type")
        .or_else(|| json.get("dbType"))
        .and_then(|v| v.as_str())
        .unwrap_or("sqlite")
        .to_string();
    let sqlite_path = json
        .get("sqlite_path")
        .or_else(|| json.get("sqlitePath"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let mysql_url = json
        .get("mysql_url")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    if db_type == "sqlite" && (sqlite_path.is_empty() || !std::path::Path::new(&sqlite_path).exists()) {
        return None;
    }

    let mut mysql_user = json
        .get("mysqlUser")
        .and_then(|v| v.as_str())
        .unwrap_or("root")
        .to_string();
    let mut mysql_pass = json
        .get("mysqlPass")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut mysql_host = json
        .get("mysqlHost")
        .and_then(|v| v.as_str())
        .unwrap_or("localhost")
        .to_string();
    let mut mysql_port = json
        .get("mysqlPort")
        .and_then(|v| v.as_str())
        .unwrap_or("3306")
        .to_string();
    let mut mysql_db = json
        .get("mysqlDb")
        .and_then(|v| v.as_str())
        .unwrap_or("ims_pro_db")
        .to_string();

    if let Some(rest) = mysql_url.strip_prefix("mysql://") {
        if let Some((userinfo, host_and_db)) = rest.split_once('@') {
            if let Some((u, p)) = userinfo.split_once(':') {
                mysql_user = u.to_string();
                mysql_pass = p.to_string();
            } else if !userinfo.is_empty() {
                mysql_user = userinfo.to_string();
            }
            if let Some((hostport, db)) = host_and_db.split_once('/') {
                if !db.is_empty() {
                    mysql_db = db.split('?').next().unwrap_or(db).to_string();
                }
                if let Some((h, pt)) = hostport.split_once(':') {
                    mysql_host = h.to_string();
                    mysql_port = pt.to_string();
                } else if !hostport.is_empty() {
                    mysql_host = hostport.to_string();
                }
            }
        }
    }

    Some(serde_json::json!({
        "found": true,
        "dbType": db_type,
        "sqlitePath": sqlite_path,
        "mysqlHost": mysql_host,
        "mysqlPort": mysql_port,
        "mysqlUser": mysql_user,
        "mysqlPass": mysql_pass,
        "mysqlDb": mysql_db,
        "wsHost": "127.0.0.1",
        "wsPort": "9001",
        "configPath": config_path.to_string_lossy(),
    }))
}

async fn is_valid_ims_sqlite(path: &std::path::Path) -> bool {
    let opts = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(path)
        .read_only(true);
    let Ok(pool) = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(2))
        .connect_with(opts)
        .await
    else {
        return false;
    };
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('users', 'bussiness', 'client_pcs', 'students')",
    )
    .fetch_one(&pool)
    .await
    .unwrap_or(0);
    pool.close().await;
    count >= 2
}

fn collect_sqlite_candidates_in_dir(
    dir: &std::path::Path,
    depth: u8,
    prioritized: &mut Vec<std::path::PathBuf>,
    others: &mut Vec<std::path::PathBuf>,
) {
    if !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if matches!(ext.as_str(), "sqlite" | "db" | "sqlite3") {
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if name.contains("ims") || name.contains("cims") {
                    prioritized.push(p);
                } else {
                    others.push(p);
                }
            }
        } else if depth > 0 && p.is_dir() {
            let folder = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if !matches!(
                folder.as_str(),
                "windows" | "program files" | "program files (x86)" | "$recycle.bin" | "system volume information" | "node_modules" | "target"
            ) {
                subdirs.push(p);
            }
        }
    }
    if depth > 0 {
        for sub in subdirs {
            collect_sqlite_candidates_in_dir(&sub, depth - 1, prioritized, others);
        }
    }
}

#[tauri::command]
async fn detect_local_ims_config() -> Result<serde_json::Value, String> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    let app_folders = ["com.smplus.ims-pro", "ims-pro"];

    if let Some(roaming) = std::env::var_os("APPDATA") {
        for folder in &app_folders {
            candidates.push(std::path::PathBuf::from(&roaming).join(folder).join("db-config.json"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        for folder in &app_folders {
            candidates.push(std::path::PathBuf::from(&local).join(folder).join("db-config.json"));
        }
    }
    if let Some(prog_data) = std::env::var_os("PROGRAMDATA") {
        for folder in &app_folders {
            candidates.push(std::path::PathBuf::from(&prog_data).join(folder).join("db-config.json"));
        }
        candidates.push(
            std::path::PathBuf::from(&prog_data)
                .join("cims-pro")
                .join("shared_db_config.json"),
        );
    }

    // Scan all Windows user profiles (e.g., when IMS Pro was configured under Admin and CIMS runs under a student user)
    let users_root = std::env::var_os("USERPROFILE")
        .and_then(|p| std::path::PathBuf::from(p).parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Users"));
    if let Ok(users) = std::fs::read_dir(&users_root) {
        for entry in users.flatten() {
            let udir = entry.path();
            if !udir.is_dir() {
                continue;
            }
            for sub in ["Roaming", "Local"] {
                for folder in &app_folders {
                    candidates.push(udir.join("AppData").join(sub).join(folder).join("db-config.json"));
                }
            }
        }
    }

    for path in candidates {
        if !path.exists() {
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        if let Some(parsed) = parse_ims_db_config_json(&json, &path) {
            return Ok(parsed);
        }
    }

    // Fallback: search common data directories & drive roots (C:, D:, E:, F:, G:) for verified IMS/CIMS SQLite DB files
    let mut search_dirs: Vec<(std::path::PathBuf, u8)> = Vec::new();
    if let Some(prog_data) = std::env::var_os("PROGRAMDATA") {
        search_dirs.push((std::path::PathBuf::from(&prog_data).join("ims-pro"), 2));
        search_dirs.push((std::path::PathBuf::from(&prog_data).join("com.smplus.ims-pro"), 2));
        search_dirs.push((std::path::PathBuf::from(&prog_data).join("cims-pro"), 2));
    }
    if let Some(user_prof) = std::env::var_os("USERPROFILE") {
        let up = std::path::PathBuf::from(user_prof);
        search_dirs.push((up.join("Documents"), 2));
        search_dirs.push((up.join("Desktop"), 1));
    }
    for letter in ['C', 'D', 'E', 'F', 'G'] {
        let root = std::path::PathBuf::from(format!("{}:\\", letter));
        if !root.exists() {
            continue;
        }
        for sub in ["ims-pro", "IMS Pro", "IMS", "IMSData", "CIMS", "data", "db", "database"] {
            search_dirs.push((root.join(sub), 2));
        }
        search_dirs.push((root, 1));
    }

    let mut prioritized = Vec::new();
    let mut others = Vec::new();
    for (dir, depth) in search_dirs {
        collect_sqlite_candidates_in_dir(&dir, depth, &mut prioritized, &mut others);
    }

    for db_file in prioritized.into_iter().chain(others.into_iter()) {
        if is_valid_ims_sqlite(&db_file).await {
            return Ok(serde_json::json!({
                "found": true,
                "dbType": "sqlite",
                "sqlitePath": db_file.to_string_lossy(),
                "mysqlHost": "localhost",
                "mysqlPort": "3306",
                "mysqlUser": "root",
                "mysqlPass": "",
                "mysqlDb": "ims_pro_db",
                "wsHost": "127.0.0.1",
                "wsPort": "9001",
                "configPath": db_file.to_string_lossy(),
            }));
        }
    }

    Ok(serde_json::json!({ "found": false }))
}

#[tauri::command]
fn exit_cims_app(app_handle: tauri::AppHandle) {
    use tauri::Manager;
    kiosk_lock::authorize_exit();

    // Close windows gracefully so WebView2/Chromium destroys its windows before
    // the process exits. `app_handle.exit()` runs `cleanup_before_exit()`, which
    // only *hides* windows on Windows; Chromium's `Chrome_WidgetWin_0` class then
    // still owns live windows and logs `Failed to unregister class ... Error = 1412`.
    // Closing the last window makes wry emit `ExitRequested`, so the app exits
    // naturally once every webview has been torn down.
    for (_, window) in app_handle.webview_windows() {
        let _ = window.close();
    }
}

#[tauri::command]
async fn get_desktop_highlight(
    db_type: String,
    db_path: String,
    sync_state: tauri::State<'_, sync_client::SharedSyncState>,
) -> Result<serde_json::Value, String> {
    let hub_cfg = { sync_state.lock().await.config.clone() };
    if let Some(hub_res) = sync_client::fetch_hub_desktop_highlight(&hub_cfg).await {
        return Ok(hub_res);
    }

    // Offline / local fallback: return business details + hourly quote
    let fallback_quotes = [
        ("शिक्षा वह सबसे शक्तिशाली हथियार है जिससे आप दुनिया बदल सकते हैं।", "नेल्सन मंडेला"),
        ("सपने वो नहीं जो हम सोते हुए देखते हैं, सपने वो हैं जो हमें सोने नहीं देते।", "डॉ. ए.पी.जे. अब्दुल कलाम"),
        ("लगातार अभ्यास ही कौशल और सफलता की कुंजी है।", "CIMS Pro"),
        ("The only way to do great work is to love what you do.", "Steve Jobs"),
    ];
    let hour_idx = {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        ((secs / 3600) as usize) % fallback_quotes.len()
    };
    let offline_quote = serde_json::json!({
        "quote": fallback_quotes[hour_idx].0,
        "author": fallback_quotes[hour_idx].1,
        "category": "inspirational",
    });

    if db_type == "sqlite" && !db_path.trim().is_empty() {
        let pool = connect_sqlite(&db_path).await?;
        let biz = sqlx::query(
            "SELECT COALESCE(bussiness_name,'') AS bussiness_name, COALESCE(address,'') AS address, \
             COALESCE(contact_person,'') AS contact_person, COALESCE(phone,'') AS phone, \
             COALESCE(email,'') AS email, COALESCE(center_code,'') AS center_code \
             FROM bussiness LIMIT 1",
        )
        .fetch_optional(&pool)
        .await
        .ok()
        .flatten();
        if let Some(b) = biz {
            use sqlx::Row;
            return Ok(serde_json::json!({
                "mode": "business",
                "business": {
                    "bussiness_name": b.try_get::<String, _>("bussiness_name").unwrap_or_default(),
                    "address": b.try_get::<String, _>("address").unwrap_or_default(),
                    "contact_person": b.try_get::<String, _>("contact_person").unwrap_or_default(),
                    "phone": b.try_get::<String, _>("phone").unwrap_or_default(),
                    "email": b.try_get::<String, _>("email").unwrap_or_default(),
                    "center_code": b.try_get::<String, _>("center_code").unwrap_or_default(),
                },
                "quote": offline_quote,
            }));
        }
    }

    Ok(serde_json::json!({
        "mode": "business",
        "business": {
            "bussiness_name": "CIMS Pro Institute",
            "address": "",
            "contact_person": "",
            "phone": "",
            "email": "",
            "center_code": "",
        },
        "quote": offline_quote,
    }))
}

#[tauri::command]
async fn get_login_history(
    db_type: String,
    db_path: String,
    user_id: i64,
) -> Result<serde_json::Value, String> {
    if db_type == "sqlite" {
        let pool = connect_sqlite(&db_path).await?;
        let mut final_user_id = user_id;
        if let Ok(count) = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM login_history WHERE user_id = ?"
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await {
            if count == 0 {
                if let Ok(resolved_id) = sqlx::query_scalar::<_, i64>(
                    "SELECT id FROM users WHERE userable_type = 'institute_student' AND userable_id = ?"
                )
                .bind(user_id)
                .fetch_one(&pool)
                .await {
                    final_user_id = resolved_id;
                }
            }
        }

        let rows = sqlx::query(
            "SELECT id, pc_name, pc_user_name, ip_address, usage_minute, login_at, logout_at
             FROM login_history
             WHERE user_id = ?
             ORDER BY id DESC"
        )
        .bind(final_user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Database error: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.get("id");
            let pc_name: Option<String> = r.get("pc_name");
            let pc_user_name: Option<String> = r.get("pc_user_name");
            let ip_address: Option<String> = r.get("ip_address");
            let usage_minute: Option<i64> = r.get::<Option<i32>, _>("usage_minute")
                .map(|v| v as i64)
                .or_else(|| r.get::<Option<i64>, _>("usage_minute"));
            let login_at: Option<String> = r.get("login_at");
            let logout_at: Option<String> = r.get("logout_at");

            list.push(serde_json::json!({
                "id": id,
                "pc_name": pc_name.unwrap_or_else(|| "N/A".to_string()),
                "pc_user_name": pc_user_name.unwrap_or_else(|| "N/A".to_string()),
                "ip_address": ip_address.unwrap_or_else(|| "N/A".to_string()),
                "usage_minute": usage_minute.unwrap_or(0),
                "login_at": login_at.unwrap_or_else(|| "N/A".to_string()),
                "logout_at": logout_at.unwrap_or_else(|| "N/A".to_string()),
            }));
        }
        Ok(serde_json::json!(list))
    } else {
        let pool = get_mysql_pool(&db_path).await?;
        let mut final_user_id = user_id;
        if let Ok(count) = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM login_history WHERE user_id = ?"
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await {
            if count == 0 {
                if let Ok(resolved_id) = sqlx::query_scalar::<_, i64>(
                    "SELECT id FROM users WHERE userable_type = 'institute_student' AND userable_id = ?"
                )
                .bind(user_id)
                .fetch_one(&pool)
                .await {
                    final_user_id = resolved_id;
                }
            }
        }

        let rows = sqlx::query(
            "SELECT id, pc_name, pc_user_name, ip_address, usage_minute, 
             DATE_FORMAT(login_at, '%Y-%m-%d %H:%i:%s') as login_at, 
             DATE_FORMAT(logout_at, '%Y-%m-%d %H:%i:%s') as logout_at
             FROM login_history
             WHERE user_id = ?
             ORDER BY id DESC"
        )
        .bind(final_user_id)
        .fetch_all(&pool)
        .await
        .map_err(|e| format!("Database error: {}", e))?;

        let mut list = Vec::new();
        for r in rows {
            use sqlx::Row;
            let id: i64 = r.try_get::<i64, _>("id").or_else(|_| r.try_get::<i32, _>("id").map(|v| v as i64)).unwrap_or(0);
            let pc_name: Option<String> = r.try_get("pc_name").unwrap_or(None);
            let pc_user_name: Option<String> = r.try_get("pc_user_name").unwrap_or(None);
            let ip_address: Option<String> = r.try_get("ip_address").unwrap_or(None);
            let usage_minute: Option<i64> = r.try_get::<i64, _>("usage_minute")
                .or_else(|_| r.try_get::<i32, _>("usage_minute").map(|v| v as i64))
                .or_else(|_| r.try_get::<Option<i64>, _>("usage_minute").map(|v| v.unwrap_or(0)))
                .or_else(|_| r.try_get::<Option<i32>, _>("usage_minute").map(|v| v.unwrap_or(0) as i64))
                .ok();
            let login_at: Option<String> = r.try_get("login_at").unwrap_or(None);
            let logout_at: Option<String> = r.try_get("logout_at").unwrap_or(None);

            list.push(serde_json::json!({
                "id": id,
                "pc_name": pc_name.unwrap_or_else(|| "N/A".to_string()),
                "pc_user_name": pc_user_name.unwrap_or_else(|| "N/A".to_string()),
                "ip_address": ip_address.unwrap_or_else(|| "N/A".to_string()),
                "usage_minute": usage_minute.unwrap_or(0),
                "login_at": login_at.unwrap_or_else(|| "N/A".to_string()),
                "logout_at": logout_at.unwrap_or_else(|| "N/A".to_string()),
            }));
        }
        Ok(serde_json::json!(list))
    }
}

// ─── Application entry ─────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    crash_report::install_panic_hook();
    let ws_state: SharedWsState = std::sync::Arc::new(
        tokio::sync::Mutex::new(ws_client::WsState::new())
    );
    let mut initial_sync = sync_client::SyncClientState::new();
    initial_sync.config = sync_client::load_hub_config();
    let sync_state: sync_client::SharedSyncState = std::sync::Arc::new(
        tokio::sync::Mutex::new(initial_sync)
    );
    let sync_state_setup = sync_state.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(ws_state)
        .manage(sync_state)
        .setup(move |app| {
            use tauri::Manager;
            use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton};

            if let Some(icon) = app.default_window_icon().cloned() {
                let _ = TrayIconBuilder::new()
                    .icon(icon)
                    .tooltip("CIMS Pro")
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click { button: MouseButton::Left, .. } = event {
                            let _ = restore_from_timer_strip(tray.app_handle().clone());
                        }
                    })
                    .build(app);
            }

            kiosk_lock::set_taskbar_visible(false);
            kiosk_lock::start_release_shortcut_hook();
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_skip_taskbar(true);
                let _ = win.set_fullscreen(true);
                let _ = win.set_focus();
            }
            let st = sync_state_setup.clone();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let is_paired = { st.lock().await.config.paired };
                if is_paired {
                    sync_client::spawn_background_sync(st, handle);
                }
            });
            Ok(())
        })
        .on_window_event(|_window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if !kiosk_lock::is_exit_allowed() {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            greet, 
            kiosk_lock::set_kiosk_lock, 
            kiosk_lock::set_task_manager_lock, 
            get_installed_apps, 
            get_desktop_shortcuts,
            launch_app,
            check_app_installed,
            test_sqlite_connection,
            test_mysql_connection,
            verify_terminal,
            get_system_info,
            start_monitoring,
            stop_monitoring,
            get_ws_status,
            send_chat_to_host,
            send_file_to_host,
            get_client_notifications,
            get_all_client_notifications,
            mark_client_notification_read,
            mark_all_client_notifications_read,
            student_login,
            lookup_student,
            get_student_profile,
            get_student_fee_details,
            change_student_password,
            get_login_history,
            logout,
            heartbeat_lab_usage,
            test_hub_connection,
            pair_with_hub,
            get_hub_sync_status,
            trigger_cims_sync,
            enforce_topmost_lock,
            minimize_to_timer_strip,
            restore_from_timer_strip,
            get_desktop_highlight,
            save_shared_db_config,
            get_shared_db_config,
            detect_local_ims_config,
            get_tech_vocabulary,
            verify_exit_password,
            exit_cims_app,
            get_student_exams,
            get_exam_questions_for_student,
            start_exam_attempt,
            submit_exam_attempt,
            get_student_exam_attempts,
            get_graded_exam_results,
            teacher_get_meta,
            teacher_get_students,
            teacher_get_attendance,
            teacher_save_attendance,
            teacher_add_payment,
            teacher_get_questions,
            teacher_add_question,
            teacher_get_question_detail,
            teacher_update_question,
            teacher_delete_question,
            crash_report::get_pending_crash_report,
            crash_report::dismiss_pending_crash_report,
            crash_report::submit_crash_report,
            crash_report::save_crash_report_file
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app_handle, event| match event {
            tauri::RunEvent::ExitRequested { api, .. } => {
                if !kiosk_lock::is_exit_allowed() {
                    api.prevent_exit();
                }
            }
            tauri::RunEvent::Exit => {
                kiosk_lock::set_taskbar_visible(true);
                kiosk_lock::set_task_manager_disabled(false);
            }
            _ => {}
        });

}
