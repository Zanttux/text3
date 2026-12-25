//! Spike #976: C# grammar whose big tables live compressed in the binary and
//! are inflated into zero-filled static memory on first use.
use std::sync::Once;
use tree_sitter_language::LanguageFn;

include!(concat!(env!("OUT_DIR"), "/tables_len.rs"));
static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tables.z"));

unsafe extern "C" {
    fn t3_packed_c_sharp() -> *const ();
    fn t3_tables_ptr() -> *mut u8;
    fn t3_tables_len() -> usize;
}

static INIT: Once = Once::new();

/// Inflate the tables (once) and return the language.
pub fn language() -> tree_sitter::Language {
    INIT.call_once(|| unsafe {
        assert_eq!(t3_tables_len(), RAW_LEN);
        let dst = std::slice::from_raw_parts_mut(t3_tables_ptr(), RAW_LEN);
        let mut core = Box::new(miniz_oxide::inflate::core::DecompressorOxide::new());
        let (status, _, n) = miniz_oxide::inflate::core::decompress(
            &mut core,
            PACKED,
            dst,
            0,
            miniz_oxide::inflate::core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
        );
        assert!(status == miniz_oxide::inflate::TINFLStatus::Done && n == RAW_LEN);
    });
    unsafe { LanguageFn::from_raw(std::mem::transmute::<unsafe extern "C" fn() -> *const (), unsafe extern "C" fn() -> *const ()>(t3_packed_c_sharp)) }.into()
}

pub const HIGHLIGHTS_QUERY: &str = tree_sitter_c_sharp::HIGHLIGHTS_QUERY;
