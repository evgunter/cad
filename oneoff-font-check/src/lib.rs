//! One-off: every answer of the crate over a font, as one digest.
pub fn answers(font: &[u8]) -> String {
    let mut all = String::new();
    for text in native_check::TEXTS { all += &format!("{:?}\n", text_outlines::outlines(&text_outlines::newest(), font, text)); }
    hex(all.as_bytes())
}
pub fn hex(b: &[u8]) -> String { use sha2::Digest; sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect() }
#[cfg(target_family = "wasm")]
mod browser {
    #[unsafe(no_mangle)] pub extern "C" fn alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n); let p = v.as_mut_ptr(); std::mem::forget(v); p }
    #[unsafe(no_mangle)] pub unsafe extern "C" fn digest(f: *const u8, fl: usize) -> *const u8 {
        Box::leak(super::answers(unsafe { std::slice::from_raw_parts(f, fl) }).into_bytes().into_boxed_slice()).as_ptr()
    }
}
