use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use image::{ImageBuffer, Rgba};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows_sys::Win32::UI::Shell::ExtractIconExW;
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

/// Extract executable's large icon to a cached PNG in `assets_dir`.
/// Returns the filename (e.g. `icon_discord_exe.png`) on success.
pub fn extract_exe_icon(exe_path: &str, exe_name_lower: &str, assets_dir: &Path) -> Option<String> {
    let safe_key: String = exe_name_lower
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let filename = format!("icon_{safe_key}.png");
    let out_path = assets_dir.join(&filename);
    if out_path.exists() {
        return Some(filename);
    }
    let _ = std::fs::create_dir_all(assets_dir);

    let wide: Vec<u16> = OsStr::new(exe_path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut hicon: HICON = ptr::null_mut();
    let count = unsafe { ExtractIconExW(wide.as_ptr(), 0, &mut hicon, ptr::null_mut(), 1) };
    if count == 0 || hicon.is_null() {
        return None;
    }

    let saved = unsafe { save_hicon_as_png(hicon, &out_path) };
    unsafe { DestroyIcon(hicon) };

    if saved {
        Some(filename)
    } else {
        None
    }
}

unsafe fn save_hicon_as_png(
    hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON,
    out_path: &Path,
) -> bool {
    let mut icon_info: ICONINFO = std::mem::zeroed();
    if GetIconInfo(hicon, &mut icon_info) == 0 {
        return false;
    }

    let hbm = icon_info.hbmColor;
    if hbm.is_null() {
        if !icon_info.hbmMask.is_null() {
            DeleteObject(icon_info.hbmMask);
        }
        return false;
    }

    let mut bmp: BITMAP = std::mem::zeroed();
    let got_obj = GetObjectW(
        hbm,
        std::mem::size_of::<BITMAP>() as i32,
        (&mut bmp as *mut BITMAP) as *mut _,
    );
    if got_obj == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        DeleteObject(icon_info.hbmColor);
        if !icon_info.hbmMask.is_null() {
            DeleteObject(icon_info.hbmMask);
        }
        return false;
    }

    let w = bmp.bmWidth as u32;
    let h = bmp.bmHeight as u32;

    let hdc = CreateCompatibleDC(ptr::null_mut());
    if hdc.is_null() {
        DeleteObject(icon_info.hbmColor);
        if !icon_info.hbmMask.is_null() {
            DeleteObject(icon_info.hbmMask);
        }
        return false;
    }

    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w as i32;
    bmi.bmiHeader.biHeight = -(h as i32); // top-down DIB
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let lines = GetDIBits(
        hdc,
        hbm,
        0,
        h,
        pixels.as_mut_ptr() as *mut _,
        &mut bmi,
        DIB_RGB_COLORS,
    );

    DeleteDC(hdc);
    DeleteObject(icon_info.hbmColor);
    if !icon_info.hbmMask.is_null() {
        DeleteObject(icon_info.hbmMask);
    }

    if lines == 0 {
        return false;
    }

    // Check if alpha channel is completely zero (legacy icon without alpha)
    let has_alpha = pixels.chunks_exact(4).any(|px| px[3] != 0);

    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let b = pixels[i];
            let g = pixels[i + 1];
            let r = pixels[i + 2];
            let a = if has_alpha { pixels[i + 3] } else { 255 };
            img.put_pixel(x, y, Rgba([r, g, b, a]));
        }
    }

    img.save(out_path).is_ok()
}
