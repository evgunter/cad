// Hostile modules and hostile answers. usage: hostile CASE
use std::time::Instant;
use text_outlines::*;
const STEPS: u64 = 2_000_000_000;
const MEM: usize = 512 << 20;
fn rss() -> String {
    std::fs::read_to_string("/proc/self/status").unwrap().lines().filter(|l| l.starts_with("VmHWM") || l.starts_with("VmPeak")).collect::<Vec<_>>().join(" ").replace('\t', " ")
}
fn module(extra: &str, body: &str) -> String {
    format!(r#"(module (memory (export "memory") 1) {extra}
      (func (export "space") (param i32) (result i32) (i32.const 0))
      (func $f (export "outlines_1") (param i32 i32) (result i64) {body}))"#)
}
fn go(name: &str, wat: &str) {
    let file = wat::parse_str(wat).unwrap();
    let t = Instant::now();
    let r = probe::module(&file, b"", STEPS, MEM, std::env::var("TEXT").ok().map_or(2, |t| t.parse().unwrap()));
    println!("{name}: {:?} in {:?}; {}", r.map(|v| v.len()), t.elapsed(), rss());
}
fn main() {
    let case = std::env::args().nth(1).unwrap();
    match &*case {
        "table" => { let n = std::env::args().nth(2).unwrap(); go("initial table", &module(&format!("(table {n} funcref)"), "(i64.const 0)")) }
        "tablegrow" => { let n = std::env::args().nth(2).unwrap(); go("table.grow", &module("(table $t 0 funcref)", &format!("(drop (table.grow $t (ref.null func) (i32.const {n}))) (i64.const 0)"))) }
        "tables" => { let n: usize = std::env::args().nth(2).unwrap().parse().unwrap(); go("many tables", &module(&"(table 10000000 funcref)".repeat(n), "(i64.const 0)")) }
        "spin" => go("plain loop to the cap", &module("", "(loop (br 0)) unreachable")),
        "fill" => go("memory.fill 500 MB in a loop", &module("", "(drop (memory.grow (i32.const 7900))) (loop (memory.fill (i32.const 0) (i32.const 7) (i32.const 500000000)) (br 0)) unreachable")),
        "div" => go("divisions", &module("", "(local i64) (local.set 2 (i64.const 1)) (loop (local.set 2 (i64.add (i64.const 9223372036854775807) (i64.div_u (i64.const -1) (i64.or (i64.const 1) (local.get 2))))) (br 0)) unreachable")),
        "nan" => go("nan", &module("", "(i64.extend_i32_u (i32.and (i32.const 0) (i32.reinterpret_f32 (f32.div (f32.const 0) (f32.const 0)))))")),
        "simd" => go("simd", &module("", "(drop (v128.const i64x2 0 0)) (i64.const 0)")),
        "mem64" => { let f = wat::parse_str(r#"(module (memory (export "memory") i64 1) (func (export "space") (param i32) (result i32) (i32.const 0)) (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#).unwrap(); println!("{:?}", probe::module(&f, b"", STEPS, MEM, 2)) }
        "locals" => go("deep with locals", &module("", &format!("(local {}) (call $f (local.get 0) (local.get 1))", "i64 ".repeat(5000)))),
        "answer" => {
            // The biggest expansion of a legal-looking answer: glyphs without contours, and contours of one line.
            let text = "I"; 
            for kind in ["glyphs", "contours"] {
                let per = if kind == "glyphs" { 48 } else { 40 };
                let n: u32 = 66_000_000 / per;
                let mut g: Vec<u8> = vec![];
                let w = |v: u32, g: &mut Vec<u8>| g.extend(v.to_le_bytes());
                if kind == "glyphs" { w(n, &mut g); for _ in 0..n { w(1, &mut g); w(0, &mut g); w(1, &mut g); g.extend([0u8; 32]); w(0, &mut g); } }
                else { w(1, &mut g); w(1, &mut g); w(0, &mut g); w(1, &mut g); g.extend([0u8; 32]); w(n, &mut g); for _ in 0..n { g.extend([0u8; 16]); w(1, &mut g); w(1, &mut g); g.extend([0u8; 16]); } }
                let mut a = vec![];
                for (t, b) in [(2u32, 1000u32), (4, 0)] { w(t, &mut a); w(4, &mut a); w(b, &mut a); }
                w(5, &mut a); w(g.len() as u32, &mut a); a.extend(&g); drop(g);
                let t = Instant::now();
                let r = probe::read(&a, text);
                println!("{kind}: answer {} bytes, ok={}, {:?}; {}", a.len(), r.is_ok(), t.elapsed(), rss());
            }
        }
        "loose" => {
            // answers that CALL.md forbids and the host may take
            let w = |ws: &[u32]| ws.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>();
            let ans = |glyphs: &[(u32, u32)]| {
                let mut g = w(&[glyphs.len() as u32]);
                for &(a, b) in glyphs { g.extend(w(&[1, a, b])); g.extend([0u8; 32]); g.extend(w(&[0])); }
                let mut o = w(&[2, 4, 1000, 4, 4, 0, 5, g.len() as u32]); o.extend(g); o
            };
            println!("no glyph for 'abc': {:?}", probe::read(&ans(&[]), "abc"));
            println!("'b' in no range: {:?}", probe::read(&ans(&[(0, 1), (2, 3)]), "abc").map(|l| l.glyphs.len()));
            println!("ranges in no order: {:?}", probe::read(&ans(&[(1, 2), (0, 1), (2, 3)]), "abc").map(|l| l.glyphs.len()));
            println!("ranges that overlap: {:?}", probe::read(&ans(&[(0, 2), (1, 3)]), "abc").map(|l| l.glyphs.len()));
            println!("line break where none is: {:?}", probe::read(&w(&[1, 8, 9, 0]), "abc"));
            println!("both ways at 0 of 'abc': {:?}", probe::read(&w(&[1, 8, 10, 0]), "abc"));
            println!("empty: {:?}", probe::read(&[], ""));
        }
        "raw" => {
            // FONT TEXT -> request.bin answer.bin
            let a: Vec<String> = std::env::args().collect();
            let font = std::fs::read(&a[2]).unwrap();
            let req = if a[3] == "-" { std::fs::read(&a[4]).unwrap() } else { probe::request(&font, &a[3]) };
            let file = std::fs::read(&a[5]).unwrap();
            let out = probe::module(&file, &req, STEPS, MEM, a[3].len()).unwrap();
            std::fs::write(&a[6], out).unwrap();
        }
        _ => panic!(),
    }
}
