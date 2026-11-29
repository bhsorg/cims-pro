// screen_capture.rs — Lightweight desktop capture using Windows GDI BitBlt
// Designed for thin clients: no GPU required, CPU-only, minimal memory

use std::io::Cursor;

#[cfg(target_os = "windows")]
mod win_capture {
    type HWND = *mut std::ffi::c_void;
    type HDC = *mut std::ffi::c_void;
    type HBITMAP = *mut std::ffi::c_void;
    type HGDIOBJ = *mut std::ffi::c_void;
    type BOOL = i32;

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

    const SRCCOPY: u32 = 0x00CC0020;
    const DIB_RGB_COLORS: u32 = 0;
    const HALFTONE: i32 = 4;

    extern "system" {
        fn GetDesktopWindow() -> HWND;
        fn GetDC(hWnd: HWND) -> HDC;
        fn ReleaseDC(hWnd: HWND, hDC: HDC) -> i32;
        fn CreateCompatibleDC(hdc: HDC) -> HDC;
        fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HBITMAP;
        fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
        fn DeleteObject(ho: HGDIOBJ) -> BOOL;
        fn DeleteDC(hdc: HDC) -> BOOL;
        fn StretchBlt(
            hdc_dest: HDC, xd: i32, yd: i32, wd: i32, hd: i32,
            hdc_src: HDC, xs: i32, ys: i32, ws: i32, hs: i32,
            rop: u32,
        ) -> BOOL;
        fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
        fn GetDIBits(
            hdc: HDC, hbm: HBITMAP, start: u32, lines: u32,
            bits: *mut u8, bmi: *mut BITMAPINFO, usage: u32,
        ) -> i32;
        fn GetSystemMetrics(index: i32) -> i32;
    }

    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;

    /// Capture the desktop screen, downscale to target_w x target_h, return raw RGB bytes
    pub fn capture_desktop_rgb(target_w: u32, target_h: u32) -> Result<(Vec<u8>, u32, u32), String> {
        unsafe {
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);

            if screen_w <= 0 || screen_h <= 0 {
                return Err("Failed to get screen dimensions".into());
            }

            let hwnd = GetDesktopWindow();
            let hdc_screen = GetDC(hwnd);
            if hdc_screen.is_null() {
                return Err("Failed to get desktop DC".into());
            }

            // Create memory DC for the downscaled capture
            let hdc_mem = CreateCompatibleDC(hdc_screen);
            if hdc_mem.is_null() {
                ReleaseDC(hwnd, hdc_screen);
                return Err("Failed to create memory DC".into());
            }

            let tw = target_w as i32;
            let th = target_h as i32;

            let hbm = CreateCompatibleBitmap(hdc_screen, tw, th);
            if hbm.is_null() {
                DeleteDC(hdc_mem);
                ReleaseDC(hwnd, hdc_screen);
                return Err("Failed to create bitmap".into());
            }

            let old_bm = SelectObject(hdc_mem, hbm as HGDIOBJ);

            // Use HALFTONE for decent quality downscaling
            SetStretchBltMode(hdc_mem, HALFTONE);

            // StretchBlt: copy full screen → downscaled bitmap
            let ok = StretchBlt(
                hdc_mem, 0, 0, tw, th,
                hdc_screen, 0, 0, screen_w, screen_h,
                SRCCOPY,
            );

            if ok == 0 {
                SelectObject(hdc_mem, old_bm);
                DeleteObject(hbm as HGDIOBJ);
                DeleteDC(hdc_mem);
                ReleaseDC(hwnd, hdc_screen);
                return Err("StretchBlt failed".into());
            }

            // Read pixels as BGRA
            let mut bmi = BITMAPINFO {
                bmi_header: BITMAPINFOHEADER {
                    bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    bi_width: tw,
                    bi_height: -th, // top-down
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: (tw * th * 4) as u32,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };

            let buf_size = (tw * th * 4) as usize;
            let mut bgra_buf = vec![0u8; buf_size];

            GetDIBits(
                hdc_mem, hbm, 0, th as u32,
                bgra_buf.as_mut_ptr(), &mut bmi, DIB_RGB_COLORS,
            );

            // Cleanup GDI resources
            SelectObject(hdc_mem, old_bm);
            DeleteObject(hbm as HGDIOBJ);
            DeleteDC(hdc_mem);
            ReleaseDC(hwnd, hdc_screen);

            // Convert BGRA → RGB (saves 25% memory, required by image crate)
            let pixel_count = (tw * th) as usize;
            let mut rgb_buf = Vec::with_capacity(pixel_count * 3);
            for i in 0..pixel_count {
                let offset = i * 4;
                rgb_buf.push(bgra_buf[offset + 2]); // R
                rgb_buf.push(bgra_buf[offset + 1]); // G
                rgb_buf.push(bgra_buf[offset]);     // B
            }

            Ok((rgb_buf, target_w, target_h))
        }
    }
}

/// Capture the desktop and encode as JPEG bytes
/// Returns JPEG data ready to send over WebSocket
pub fn capture_jpeg(quality: u8) -> Result<Vec<u8>, String> {
    let target_w: u32 = 640;
    let target_h: u32 = 360;

    #[cfg(target_os = "windows")]
    {
        let (rgb_data, w, h) = win_capture::capture_desktop_rgb(target_w, target_h)?;

        let img = image::RgbImage::from_raw(w, h, rgb_data)
            .ok_or_else(|| "Failed to create image from capture data".to_string())?;

        let mut jpeg_buf = Cursor::new(Vec::with_capacity(65536)); // 64KB initial
        let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_buf, quality);
        img.write_with_encoder(encoder)
            .map_err(|e| format!("JPEG encode failed: {}", e))?;

        Ok(jpeg_buf.into_inner())
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (target_w, target_h, quality);
        Err("Screen capture is only supported on Windows".into())
    }
}
