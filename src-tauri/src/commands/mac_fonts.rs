//! The font families installed on macOS, for the subtitle font choice. macOS has no fontconfig
//! (`fc-list`), so `fonts::list_system_fonts` asks Core Text instead; the names then go through
//! the same checks, sorting and cap as the Linux list.

use crate::commands::fonts::parse_fc_families;

/// Family names as Core Text reports them, without the hidden system families (their names
/// start with a dot, like `.SF NS`, and cannot be picked by name). Sorted, deduplicated and
/// capped like `parse_fc_families`.
pub fn visible_families<I: IntoIterator<Item = String>>(names: I) -> Vec<String> {
    let lines: Vec<String> = names.into_iter().filter(|name| !name.trim_start().starts_with('.')).collect();
    parse_fc_families(&lines.join("\n"))
}

/// The installed families, from `CTFontManagerCopyAvailableFontFamilyNames`.
#[cfg(target_os = "macos")]
pub fn installed_families() -> Vec<String> {
    use std::ffi::{c_char, c_void, CStr};

    #[link(name = "CoreText", kind = "framework")]
    extern "C" {
        fn CTFontManagerCopyAvailableFontFamilyNames() -> *const c_void;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
        fn CFStringGetCString(string: *const c_void, buffer: *mut c_char, size: isize, encoding: u32) -> u8;
        fn CFRelease(object: *const c_void);
    }
    /// `kCFStringEncodingUTF8`.
    const UTF8: u32 = 0x0800_0100;
    /// Room for the longest kept name (100 characters) at up to 4 bytes each, plus the NUL;
    /// a longer name fails to copy and is skipped, as `parse_fc_families` would drop it anyway.
    const NAME_BUFFER_BYTES: usize = 512;

    // SAFETY: the "Copy" function returns an owned CFArray of CFStrings (or null), released
    // once below; each element is only read while the array is alive, into a buffer whose
    // length is passed along.
    let names = unsafe {
        let array = CTFontManagerCopyAvailableFontFamilyNames();
        if array.is_null() {
            return Vec::new();
        }
        let mut names = Vec::new();
        let mut buffer = [0 as c_char; NAME_BUFFER_BYTES];
        for index in 0..CFArrayGetCount(array) {
            let string = CFArrayGetValueAtIndex(array, index);
            if !string.is_null() && CFStringGetCString(string, buffer.as_mut_ptr(), buffer.len() as isize, UTF8) != 0 {
                names.push(CStr::from_ptr(buffer.as_ptr()).to_string_lossy().into_owned());
            }
        }
        CFRelease(array);
        names
    };
    visible_families(names)
}
