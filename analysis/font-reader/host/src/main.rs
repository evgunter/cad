use std::time::Instant;
use wasmi::*;
struct M { s: Store<()>, mem: Memory, a: TypedFunc<u32, u32>, r: TypedFunc<(u32, u32, u32, u32), u64>, font: (u32, u32) }
impl M {
    fn new(p: &str, font: &[u8]) -> M {
        let e = Engine::default();
        let m = Module::new(&e, &std::fs::read(p).unwrap()[..]).unwrap();
        assert_eq!(m.imports().count(), 0);
        let mut s = Store::new(&e, ());
        let i = Linker::<()>::new(&e).instantiate_and_start(&mut s, &m).unwrap();
        let mem = i.get_memory(&s, "memory").unwrap();
        let a = i.get_typed_func(&s, "alloc").unwrap();
        let r = i.get_typed_func(&s, "run").unwrap();
        let mut x = M { s, mem, a, r, font: (0, 0) };
        x.font = x.put(font);
        x
    }
    fn put(&mut self, b: &[u8]) -> (u32, u32) { let p = self.a.call(&mut self.s, b.len() as u32).unwrap(); self.mem.write(&mut self.s, p as usize, b).unwrap(); (p, b.len() as u32) }
    fn draw(&mut self, t: &str) -> Vec<u8> {
        let t = self.put(t.as_bytes());
        let o = self.r.call(&mut self.s, (self.font.0, self.font.1, t.0, t.1)).unwrap();
        let mut v = vec![0; (o & 0xffff_ffff) as usize]; self.mem.read(&self.s, (o >> 32) as usize, &mut v).unwrap(); v
    }
}
fn main() {
    let words = ["R2", "PN-4471 REV B", "AVATAR To We", "office affluent fjord", "Ø12.5 ±0.1", "M6×1 -> == !=", "Größe ñandú", "e\u{301}cole", "Ёлка ГОСТ", "Ωμέγα", "سلام", "नमस्ते", "שלום", "<= >= www ***"];
    let (mut n, mut same_o, mut same_n, mut moved) = (0, 0, 0, vec![]);
    let (mut load, mut tw, mut tn) = (0.0, 0.0, 0.0);
    let mut fonts = 0;
    for p in std::env::args().skip(1) {
        let f = std::fs::read(&p).unwrap();
        if f.starts_with(b"ttcf") { continue }
        fonts += 1;
        let t = Instant::now();
        let (mut o, mut w) = (M::new("old.wasm", &f), M::new("new.wasm", &f));
        load += t.elapsed().as_secs_f64() / 2.0;
        for s in words {
            let t = Instant::now(); let a = o.draw(s); tw += t.elapsed().as_secs_f64();
            let t = Instant::now(); let b = font_old::draw(&f, s); tn += t.elapsed().as_secs_f64();
            let (c, d) = (w.draw(s), font_new::draw(&f, s));
            n += 1; same_o += (a == b) as u32; same_n += (c == d) as u32;
            if b != d { moved.push(format!("{} {s:?}", p.rsplit('/').next().unwrap())) }
        }
    }
    println!("fonts {fonts}, strings {n}; interpreted = native: old {same_o}, new {same_n}");
    println!("load a module {:.1} ms; a string interpreted {:.3} ms, native {:.4} ms", load / fonts as f64 * 1e3, tw / n as f64 * 1e3, tn / n as f64 * 1e3);
    println!("old and new versions differ on {}: {:?}", moved.len(), &moved[..moved.len().min(12)]);
}
