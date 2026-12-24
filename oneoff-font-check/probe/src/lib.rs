//! One-off: every answer of a reader over a font, in the interpreter.
use wasmi::*;
pub const WORDS: [&str; 14] = ["R2", "PN-4471 REV B", "AVATAR To We", "office affluent fjord", "Ø12.5 ±0.1", "M6×1 -> == !=", "Größe ñandú", "e\u{301}cole", "Ёлка ГОСТ", "Ωμέγα", "سلام", "नमस्ते", "שלום", "<= >= www ***"];
/// Each word's record, its length in front.
pub fn interpreted(reader: &[u8], font: &[u8]) -> Vec<u8> {
    let e = Engine::default();
    let m = Module::new(&e, reader).unwrap();
    assert_eq!(m.imports().count(), 0);
    let mut out = vec![];
    for w in WORDS {
        let mut s = Store::new(&e, ());
        let i = Linker::<()>::new(&e).instantiate_and_start(&mut s, &m).unwrap();
        let mem = i.get_memory(&s, "memory").unwrap();
        let a = i.get_typed_func::<u32, u32>(&s, "alloc").unwrap();
        let r = i.get_typed_func::<(u32, u32, u32, u32), u64>(&s, "run").unwrap();
        let f = a.call(&mut s, font.len() as u32).unwrap();
        mem.write(&mut s, f as usize, font).unwrap();
        let t = a.call(&mut s, w.len() as u32).unwrap();
        mem.write(&mut s, t as usize, w.as_bytes()).unwrap();
        let o = r.call(&mut s, (f, font.len() as u32, t, w.len() as u32)).unwrap();
        let mut v = vec![0; (o & 0xffff_ffff) as usize];
        mem.read(&s, (o >> 32) as usize, &mut v).unwrap();
        out.extend((v.len() as u32).to_le_bytes());
        out.extend(v);
    }
    out
}
pub fn native(draw: fn(&[u8], &str) -> Vec<u8>, font: &[u8]) -> Vec<u8> {
    WORDS.iter().flat_map(|w| { let v = draw(font, w); let mut o = (v.len() as u32).to_le_bytes().to_vec(); o.extend(v); o }).collect()
}
pub fn hex(b: &[u8]) -> String { use sha2::Digest; sha2::Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect() }
#[cfg(target_family = "wasm")]
mod browser {
    #[unsafe(no_mangle)] pub extern "C" fn alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n); let p = v.as_mut_ptr(); std::mem::forget(v); p }
    #[unsafe(no_mangle)] pub unsafe extern "C" fn digest(r: *const u8, rl: usize, f: *const u8, fl: usize) -> *const u8 {
        let (r, f) = unsafe { (std::slice::from_raw_parts(r, rl), std::slice::from_raw_parts(f, fl)) };
        Box::leak(super::hex(&super::interpreted(r, f)).into_bytes().into_boxed_slice()).as_ptr()
    }
}
