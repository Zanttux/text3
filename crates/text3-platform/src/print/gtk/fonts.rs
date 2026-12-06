//! The editor's font for Linux prints (#636): Pango finds fonts through
//! fontconfig, which does not know the fonts that ship with Text³ (Hack,
//! egui's built-in font, and the bundled families), so without this a
//! print falls back to the system's monospaced font and its pages differ
//! from the screen, macOS and Windows.
//!
//! On the GTK thread, before a job's first layout, a font that fontconfig
//! does not list is given to it as an application font
//! (`FcConfigAppFontAddFile`): the job's font data goes into an anonymous
//! in-memory file (`memfd_create`) that fontconfig, FreeType, HarfBuzz
//! and Cairo open as `/proc/self/fd/N`. Nothing is written to disk and
//! the user's fontconfig settings are not touched; the font is visible
//! only inside this process. Each font is copied once and kept for the
//! process's life (fontconfig and Pango may open it again at any time);
//! it is added again if fontconfig reloads its configuration.
//!
//! Pango's font map for the GTK thread keeps the fonts it has listed, so
//! it is told when one is added (`pango_fc_font_map_config_changed`).
//!
//! Pango 1.44 and later round glyph positions to whole device units,
//! which on a print context are points: Hack's 6.02 pt advance became
//! 6 pt, so a page held 87 columns instead of macOS's and Windows' 86 and
//! each row's glyphs drifted from their columns. Print layouts keep exact
//! positions ([`unrounded`]).
//!
//! fontconfig and Pango are not linked: they are looked up with
//! `dlopen(RTLD_NOLOAD)`, which only finds them once GTK has loaded them.
//! Without them the job keeps its family name, as before.

use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
use std::sync::{Mutex, OnceLock};

use super::super::PrintFont;

type Ptr = *mut c_void;

/// fontconfig's `FcFontSet`: the patterns `FcFontList` returns (only the
/// count is read).
#[repr(C)]
#[allow(dead_code)]
struct FcFontSet {
    nfont: c_int,
    sfont: c_int,
    fonts: *mut Ptr,
}

/// `FcResultMatch`.
const FC_RESULT_MATCH: c_int = 0;

/// Declares the fontconfig, Pango and GObject functions used here as a
/// struct of function pointers, looked up by name.
macro_rules! fc_api {
    ($($field:ident = $name:literal: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        /// The functions used here (fontconfig 2.x, Pango 1.x, GObject 2.x).
        struct Fc {
            $($field: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)*
        }

        impl Fc {
            /// Looks the functions up with `sym`; `None` if one is missing.
            ///
            /// # Safety
            /// `sym` returns the address of the named function of the
            /// loaded fontconfig, Pango or GObject library (or null), whose
            /// C signature is the one declared here (fontconfig.h,
            /// pangocairo.h, pangofc-fontmap.h, gtype.h).
            #[allow(unsafe_code)]
            unsafe fn load(sym: impl Fn(&CStr) -> Ptr) -> Option<Self> {
                // SAFETY: each pointer is the named fontconfig function,
                // whose C signature is the one declared (the transmute
                // only gives it its type).
                unsafe {
                    Some(Self {
                        $($field: {
                            let p = sym($name);
                            if p.is_null() {
                                return None;
                            }
                            std::mem::transmute::<Ptr, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(p)
                        },)*
                    })
                }
            }
        }
    };
}

fc_api! {
    pattern_create = c"FcPatternCreate": fn() -> Ptr;
    pattern_destroy = c"FcPatternDestroy": fn(Ptr);
    pattern_add_string = c"FcPatternAddString": fn(Ptr, *const c_char, *const c_char) -> c_int;
    pattern_get_string = c"FcPatternGetString": fn(Ptr, *const c_char, c_int, *mut *const c_char) -> c_int;
    object_set_create = c"FcObjectSetCreate": fn() -> Ptr;
    object_set_add = c"FcObjectSetAdd": fn(Ptr, *const c_char) -> c_int;
    object_set_destroy = c"FcObjectSetDestroy": fn(Ptr);
    font_list = c"FcFontList": fn(Ptr, Ptr, Ptr) -> *mut FcFontSet;
    font_set_destroy = c"FcFontSetDestroy": fn(*mut FcFontSet);
    free_type_query = c"FcFreeTypeQuery": fn(*const c_char, c_uint, Ptr, *mut c_int) -> Ptr;
    app_font_add_file = c"FcConfigAppFontAddFile": fn(Ptr, *const c_char) -> c_int;
    default_font_map = c"pango_cairo_font_map_get_default": fn() -> Ptr;
    fc_font_map_type = c"pango_fc_font_map_get_type": fn() -> usize;
    config_changed = c"pango_fc_font_map_config_changed": fn(Ptr);
    is_a = c"g_type_check_instance_is_a": fn(Ptr, usize) -> c_int;
}

/// The libraries the functions come from, all loaded by GTK.
const LIBRARIES: [&CStr; 4] = [
    c"libfontconfig.so.1",
    c"libpangocairo-1.0.so.0",
    c"libpangoft2-1.0.so.0",
    c"libgobject-2.0.so.0",
];

/// fontconfig and Pango, as loaded by GTK; `None` when one is not loaded
/// or lacks a function.
fn fc() -> Option<&'static Fc> {
    static FC: OnceLock<Option<Fc>> = OnceLock::new();
    FC.get_or_init(|| {
        // SAFETY: RTLD_NOLOAD only returns a handle to a library already
        // loaded (by GTK), never loads one; the handles are never closed.
        // They are the libraries named by their sonames, see `Fc::load`.
        #[allow(unsafe_code)]
        unsafe {
            let mut libs = Vec::with_capacity(LIBRARIES.len());
            for name in LIBRARIES {
                let lib = libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
                if lib.is_null() {
                    return None;
                }
                libs.push(lib);
            }
            Fc::load(|name| {
                libs.iter()
                    .map(|&lib| libc::dlsym(lib, name.as_ptr()))
                    .find(|p| !p.is_null())
                    .unwrap_or(std::ptr::null_mut())
            })
        }
    })
    .as_ref()
}

impl Fc {
    /// Whether fontconfig lists `family` (system or application fonts;
    /// fontconfig compares names ignoring case and spaces).
    fn lists(&self, family: &CStr) -> bool {
        // SAFETY: a pattern and an object set made here, both destroyed
        // here; the strings are NUL-terminated and copied by fontconfig;
        // the font set returned by FcFontList is read (its count only)
        // and destroyed.
        #[allow(unsafe_code)]
        unsafe {
            let pattern = (self.pattern_create)();
            let objects = (self.object_set_create)();
            if pattern.is_null() || objects.is_null() {
                if !pattern.is_null() {
                    (self.pattern_destroy)(pattern);
                }
                if !objects.is_null() {
                    (self.object_set_destroy)(objects);
                }
                return false;
            }
            (self.pattern_add_string)(pattern, c"family".as_ptr(), family.as_ptr());
            (self.object_set_add)(objects, c"family".as_ptr());
            let set = (self.font_list)(std::ptr::null_mut(), pattern, objects);
            let found = !set.is_null() && (*set).nfont > 0;
            if !set.is_null() {
                (self.font_set_destroy)(set);
            }
            (self.object_set_destroy)(objects);
            (self.pattern_destroy)(pattern);
            found
        }
    }

    /// The family name of face `index` in the font file at `path`.
    fn family_of(&self, path: &CStr, index: u32) -> Option<CString> {
        let mut count: c_int = 0;
        // SAFETY: FcFreeTypeQuery reads the file and returns a new pattern
        // (or null), destroyed here; the family string belongs to the
        // pattern and is copied before that.
        #[allow(unsafe_code)]
        unsafe {
            let pattern =
                (self.free_type_query)(path.as_ptr(), index, std::ptr::null_mut(), &mut count);
            if pattern.is_null() {
                return None;
            }
            let mut s: *const c_char = std::ptr::null();
            let family = ((self.pattern_get_string)(pattern, c"family".as_ptr(), 0, &mut s)
                == FC_RESULT_MATCH
                && !s.is_null())
            .then(|| CStr::from_ptr(s).to_owned());
            (self.pattern_destroy)(pattern);
            family
        }
    }

    /// Adds the font file at `path` to the current configuration's
    /// application fonts, and tells this thread's Pango font map (which
    /// GTK's print context draws with, and which keeps the fonts it has
    /// listed) that the configuration changed.
    fn add(&self, path: &CStr) -> bool {
        // SAFETY: a NUL-terminated path, copied by fontconfig; a null
        // configuration means the current one. The default font map is
        // this thread's (not owned here), and is told of the change only
        // when it is a fontconfig font map.
        #[allow(unsafe_code)]
        unsafe {
            if (self.app_font_add_file)(std::ptr::null_mut(), path.as_ptr()) == 0 {
                return false;
            }
            let map = (self.default_font_map)();
            if !map.is_null() && (self.is_a)(map, (self.fc_font_map_type)()) != 0 {
                (self.config_changed)(map);
            }
            true
        }
    }
}

/// A font given to fontconfig: which job font it is, and its family name
/// and the in-memory file that holds it (kept open for the process's
/// life), or `None` when it could not be registered (not tried again).
struct Registered {
    key: (usize, u64, u32),
    font: Option<(CString, CString, std::fs::File)>,
}

static REGISTERED: Mutex<Vec<Registered>> = Mutex::new(Vec::new());

/// What identifies font data: its length, a hash of its bytes and the
/// face's index.
fn key(data: &[u8], index: u32) -> (usize, u64, u32) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    (data.len(), h.finish(), index)
}

/// An anonymous in-memory file holding `data`, sealed against changes,
/// and the path through which other code in this process opens it.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn memory_file(data: &[u8]) -> Option<(std::fs::File, CString)> {
    use std::io::Write;
    use std::os::fd::{AsRawFd, FromRawFd};
    // SAFETY: memfd_create with a NUL-terminated name returns a new file
    // descriptor (or -1), owned from here by the `File`.
    #[allow(unsafe_code)]
    let mut file = unsafe {
        let fd = libc::memfd_create(
            c"text3-print-font".as_ptr(),
            libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
        );
        if fd < 0 {
            return None;
        }
        std::fs::File::from_raw_fd(fd)
    };
    file.write_all(data).ok()?;
    // SAFETY: fcntl on the descriptor the `File` owns; the seals keep the
    // font's bytes as written for everyone who opens it.
    #[allow(unsafe_code)]
    let sealed = unsafe {
        libc::fcntl(
            file.as_raw_fd(),
            libc::F_ADD_SEALS,
            libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_WRITE,
        )
    } == 0;
    if !sealed {
        return None;
    }
    let path = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()?;
    Some((file, path))
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn memory_file(_data: &[u8]) -> Option<(std::fs::File, CString)> {
    None
}

/// The family Pango should draw `font` with, on the GTK thread before the
/// job's layout: the job's family when fontconfig lists it; otherwise the
/// font's data is given to fontconfig (once) and its family name is
/// returned. `None` means the system's monospaced font. A font that
/// cannot be registered is logged once and not tried again.
///
/// The second value tells whether it is the font's data given to
/// fontconfig (not a family fontconfig lists by name, nor the system's
/// monospaced font): only then are the data's metrics the drawn font's
/// (#677).
pub(super) fn family_and_source(font: &PrintFont) -> (Option<CString>, bool) {
    let named = font
        .family
        .as_deref()
        .filter(|f| !f.is_empty())
        .and_then(|f| CString::new(f.replace('\0', "")).ok());
    let Some(fc) = fc() else {
        return (named, false);
    };
    if let Some(f) = &named
        && fc.lists(f)
    {
        return (named, false);
    }
    let Some((data, index)) = &font.data else {
        return (named, false);
    };
    let Ok(mut registered) = REGISTERED.lock() else {
        return (named, false);
    };
    let k = key(data, *index);
    let i = match registered.iter().position(|r| r.key == k) {
        Some(i) => i,
        None => {
            let font = memory_file(data).and_then(|(file, path)| {
                let family = fc.family_of(&path, *index)?;
                Some((family, path, file))
            });
            if font.is_none() {
                eprintln!("text3: the print font could not be given to fontconfig");
            }
            registered.push(Registered { key: k, font });
            registered.len() - 1
        }
    };
    let r = &mut registered[i];
    let Some((family, path, _)) = &r.font else {
        return (named, false);
    };
    // Added at the first print, and again if fontconfig has reloaded its
    // configuration since (which drops application fonts).
    if !fc.lists(family) && !fc.add(path) {
        eprintln!("text3: the print font could not be given to fontconfig");
        r.font = None;
        return (named, false);
    }
    (Some(family.clone()), true)
}

/// Pango's switch for rounded glyph positions (Pango 1.44 and later).
struct Rounding {
    layout_context: unsafe extern "C" fn(Ptr) -> Ptr,
    set_round_glyph_positions: unsafe extern "C" fn(Ptr, c_int),
    context_changed: unsafe extern "C" fn(Ptr),
}

/// The functions behind [`unrounded`]; `None` with a Pango before 1.44,
/// which does not round.
fn rounding() -> Option<&'static Rounding> {
    static R: OnceLock<Option<Rounding>> = OnceLock::new();
    R.get_or_init(|| {
        // SAFETY: RTLD_NOLOAD only returns a handle to Pango, already
        // loaded by GTK; never closed. Each symbol is the named Pango
        // function, whose C signature is the one declared in `Rounding`
        // (pango-layout.h, pango-context.h); the transmute only gives it
        // that type.
        #[allow(unsafe_code)]
        unsafe {
            let lib = libc::dlopen(
                c"libpango-1.0.so.0".as_ptr(),
                libc::RTLD_NOW | libc::RTLD_NOLOAD,
            );
            if lib.is_null() {
                return None;
            }
            let sym = |name: &CStr| {
                let p = libc::dlsym(lib, name.as_ptr());
                (!p.is_null()).then_some(p)
            };
            Some(Rounding {
                layout_context: std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> Ptr>(sym(
                    c"pango_layout_get_context",
                )?),
                set_round_glyph_positions: std::mem::transmute::<
                    Ptr,
                    unsafe extern "C" fn(Ptr, c_int),
                >(sym(
                    c"pango_context_set_round_glyph_positions",
                )?),
                context_changed: std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr)>(sym(
                    c"pango_layout_context_changed",
                )?),
            })
        }
    })
    .as_ref()
}

/// Glyphs in `layout` (a new print layout, which has its own context) are
/// measured and placed at exact positions, not rounded to whole points.
pub(super) fn unrounded(layout: Ptr) {
    let Some(r) = rounding() else {
        return;
    };
    // SAFETY: a valid layout on the GTK thread; its context is not owned
    // here and belongs to this layout only (made by
    // gtk_print_context_create_pango_layout).
    #[allow(unsafe_code)]
    unsafe {
        let ctx = (r.layout_context)(layout);
        if !ctx.is_null() {
            (r.set_round_glyph_positions)(ctx, 0);
            (r.context_changed)(layout);
        }
    }
}
