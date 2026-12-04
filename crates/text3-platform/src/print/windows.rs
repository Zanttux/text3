//! Windows printing with the common print dialog (PrintDlgEx) and GDI
//! (ADR 0005, spike: compiles for Windows, not yet run on a printer).

use windows_sys::Win32::Foundation::{GlobalFree, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    CLIP_DEFAULT_PRECIS, CreateDCW, CreateFontW, DEFAULT_CHARSET, DEFAULT_QUALITY, DeleteDC,
    DeleteObject, ExtTextOutW, FF_MODERN, FIXED_PITCH, FW_NORMAL, GetDeviceCaps,
    GetTextExtentPoint32W, HDC, HORZRES, LOGPIXELSX, LOGPIXELSY, OUT_DEFAULT_PRECIS, SelectObject,
    SetBkMode, SetTextColor, TRANSPARENT, VERTRES,
};
use windows_sys::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows_sys::Win32::UI::Controls::Dialogs::{
    PD_NOCURRENTPAGE, PD_NOPAGENUMS, PD_NOSELECTION, PD_RESULT_PRINT, PD_RETURNDC,
    PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW, PrintDlgExW, START_PAGE_GENERAL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

use super::{Destination, HEADER_ROWS, PrintFont, PrintSource};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// The printer's device context from the print dialog, or the built-in
/// "Microsoft Print to PDF" printer for a file.
fn device(to: &Destination) -> Result<HDC, String> {
    if let Destination::File { .. } = to {
        let name = wide("Microsoft Print to PDF");
        // SAFETY: valid NUL-terminated device name; no DEVMODE.
        #[allow(unsafe_code)]
        let dc = unsafe {
            CreateDCW(
                std::ptr::null(),
                name.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        return if dc.is_null() {
            Err("no Microsoft Print to PDF printer".into())
        } else {
            Ok(dc)
        };
    }
    // SAFETY: PRINTDLGEXW is plain data; zeroed is its documented start.
    #[allow(unsafe_code)]
    let mut pd: PRINTDLGEXW = unsafe { std::mem::zeroed() };
    pd.lStructSize = std::mem::size_of::<PRINTDLGEXW>() as u32;
    // SAFETY: no arguments; the editor window is in front when printing.
    #[allow(unsafe_code)]
    let owner = unsafe { GetForegroundWindow() };
    pd.hwndOwner = owner;
    pd.Flags = PD_RETURNDC
        | PD_NOPAGENUMS
        | PD_NOSELECTION
        | PD_NOCURRENTPAGE
        | PD_USEDEVMODECOPIESANDCOLLATE;
    pd.nCopies = 1;
    pd.nStartPage = START_PAGE_GENERAL;
    // SAFETY: `pd` is initialised as PrintDlgEx documents.
    #[allow(unsafe_code)]
    let hr = unsafe { PrintDlgExW(&mut pd) };
    // SAFETY: the dialog allocated these handles (or left them null).
    #[allow(unsafe_code)]
    unsafe {
        if !pd.hDevMode.is_null() {
            GlobalFree(pd.hDevMode);
        }
        if !pd.hDevNames.is_null() {
            GlobalFree(pd.hDevNames);
        }
    }
    if hr < 0 || pd.dwResultAction != PD_RESULT_PRINT || pd.hDC.is_null() {
        if !pd.hDC.is_null() {
            // SAFETY: the DC returned by the dialog.
            #[allow(unsafe_code)]
            unsafe {
                DeleteDC(pd.hDC);
            }
        }
        return Err("cancelled".into());
    }
    Ok(pd.hDC)
}

pub(super) fn print(
    title: &str,
    mut source: Box<dyn PrintSource>,
    font: &PrintFont,
    to: Destination,
) -> Result<usize, String> {
    let dc = device(&to)?;
    let result = print_on(dc, title, source.as_mut(), font, &to);
    // SAFETY: `dc` came from CreateDCW or the dialog and is no longer used.
    #[allow(unsafe_code)]
    unsafe {
        DeleteDC(dc);
    }
    result
}

fn print_on(
    dc: HDC,
    title: &str,
    source: &mut dyn PrintSource,
    font: &PrintFont,
    to: &Destination,
) -> Result<usize, String> {
    // SAFETY: GDI calls on a valid printer DC; every string is a live
    // UTF-16 buffer with the length passed next to it; the font is
    // deselected and deleted before returning.
    #[allow(unsafe_code)]
    unsafe {
        let (dpi_x, dpi_y) = (
            GetDeviceCaps(dc, LOGPIXELSX as _),
            GetDeviceCaps(dc, LOGPIXELSY as _),
        );
        // Half an inch inside the printable area on every side.
        let (mx, my) = (dpi_x / 2, dpi_y / 2);
        let w = GetDeviceCaps(dc, HORZRES as _) - 2 * mx;
        let h = GetDeviceCaps(dc, VERTRES as _) - 2 * my;
        let face = wide(font.family.as_deref().unwrap_or("Consolas"));
        let height = -((font.size * f64::from(dpi_y) / 72.0).round() as i32);
        let hfont = CreateFontW(
            height,
            0,
            0,
            0,
            FW_NORMAL as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            DEFAULT_QUALITY as u32,
            (FIXED_PITCH | FF_MODERN) as u32,
            face.as_ptr(),
        );
        let old = SelectObject(dc, hfont);
        let digits = wide("0000000000");
        let mut size = SIZE { cx: 0, cy: 0 };
        GetTextExtentPoint32W(dc, digits.as_ptr(), 10, &mut size);
        let advance = (f64::from(size.cx) / 10.0).max(1.0);
        let line = size.cy.max(1);
        let cols = (f64::from(w) / advance).floor().max(1.0) as usize;
        let rows = ((h / line) as usize).saturating_sub(HEADER_ROWS).max(1);
        let pages = source.layout(cols, rows).max(1);
        SetBkMode(dc, TRANSPARENT as i32);

        let name = wide(title);
        let output = match to {
            Destination::File { path, .. } => Some(wide(&path.to_string_lossy())),
            Destination::Dialog => None,
        };
        let doc = DOCINFOW {
            cbSize: std::mem::size_of::<DOCINFOW>() as i32,
            lpszDocName: name.as_ptr(),
            lpszOutput: output.as_ref().map_or(std::ptr::null(), |o| o.as_ptr()),
            lpszDatatype: std::ptr::null(),
            fwType: 0,
        };
        let text = |x: i32, y: i32, s: &str, rgb: [u8; 3]| {
            let u: Vec<u16> = s.encode_utf16().collect();
            let c = u32::from(rgb[0]) | u32::from(rgb[1]) << 8 | u32::from(rgb[2]) << 16;
            SetTextColor(dc, c);
            ExtTextOutW(
                dc,
                x,
                y,
                0,
                std::ptr::null(),
                u.as_ptr(),
                u.len() as u32,
                std::ptr::null(),
            );
        };
        let mut ok = StartDocW(dc, &doc) > 0;
        for page in 0..pages {
            if !ok || StartPage(dc) <= 0 {
                ok = false;
                break;
            }
            let grey = [0x6e, 0x6e, 0x6e];
            let (left, right) = source.header(page, pages);
            text(mx, my, &left, grey);
            let r = wide(&right);
            let mut rs = SIZE { cx: 0, cy: 0 };
            GetTextExtentPoint32W(dc, r.as_ptr(), r.len() as i32 - 1, &mut rs);
            text(mx + w - rs.cx, my, &right, grey);
            for (i, row) in source.rows(page).iter().enumerate() {
                let y = my + (i + HEADER_ROWS) as i32 * line;
                for run in row {
                    let x = mx + (run.col as f64 * advance).round() as i32;
                    text(x, y, &run.text, run.rgb);
                }
            }
            ok = EndPage(dc) > 0;
        }
        if ok {
            EndDoc(dc);
        } else {
            AbortDoc(dc);
        }
        SelectObject(dc, old);
        DeleteObject(hfont);
        if ok {
            Ok(pages)
        } else {
            Err("the printer refused the job".into())
        }
    }
}
