use harfrust::{FontRef, ShapeOptions, ShaperData, UnicodeBuffer};
use skrifa::{MetadataProvider, instance::{LocationRef, Size}, outline::{DrawSettings, OutlinePen}};
struct P(Vec<u8>);
impl P { fn p(&mut self, t: u8, c: &[f32]) { self.0.push(t); for x in c { self.0.extend(x.to_bits().to_le_bytes()) } } }
impl OutlinePen for P {
    fn move_to(&mut self, x: f32, y: f32) { self.p(0, &[x, y]) }
    fn line_to(&mut self, x: f32, y: f32) { self.p(1, &[x, y]) }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { self.p(2, &[a, b, x, y]) }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { self.p(3, &[a, b, c, d, x, y]) }
    fn close(&mut self) { self.p(4, &[]) }
}
/// Font bytes and a string in; glyphs, places and outlines out.
pub fn draw(font: &[u8], text: &str) -> Vec<u8> {
    let Ok(f) = FontRef::new(font) else { return vec![255] };
    let data = ShaperData::new(&f);
    let shaper = data.shaper(&f).build();
    let mut b = UnicodeBuffer::new();
    b.push_str(text);
    b.guess_segment_properties();
    let g = shaper.shape(b, ShapeOptions::new());
    let Ok(sf) = skrifa::FontRef::new(font) else { return vec![254] };
    let outlines = sf.outline_glyphs();
    let mut pen = P(vec![]);
    for (i, p) in g.glyph_infos().iter().zip(g.glyph_positions()) {
        for v in [i.glyph_id as i32, i.cluster as i32, p.x_advance, p.y_advance, p.x_offset, p.y_offset] { pen.0.extend(v.to_le_bytes()) }
        if let Some(o) = outlines.get(skrifa::GlyphId::new(i.glyph_id)) {
            let _ = o.draw(DrawSettings::unhinted(Size::unscaled(), LocationRef::default()), &mut pen);
        }
    }
    pen.0
}
#[cfg(target_family="wasm")] #[unsafe(no_mangle)] pub extern "C" fn alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n); let p = v.as_mut_ptr(); std::mem::forget(v); p }
#[cfg(target_family="wasm")] #[unsafe(no_mangle)] pub unsafe extern "C" fn run(f: *const u8, fl: usize, t: *const u8, tl: usize) -> u64 {
    let r = unsafe { draw(std::slice::from_raw_parts(f, fl), std::str::from_utf8_unchecked(std::slice::from_raw_parts(t, tl))) };
    let o = ((r.as_ptr() as u64) << 32) | r.len() as u64; std::mem::forget(r); o
}
