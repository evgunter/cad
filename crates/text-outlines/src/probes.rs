//! Reviewer R1's probes. Never merged.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use std::time::Instant;

use crate::run::{self, CAPS, Caps};
use crate::{Refusal, newest, outlines};

const LATIN: &[u8] = include_bytes!("../tests/fonts/Cantarell-Regular.otf");
const ARABIC: &[u8] = include_bytes!("../tests/fonts/NotoNaskhArabic-Regular.ttf");

fn rss_kb() -> usize {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    let l = s.lines().find(|l| l.starts_with("VmRSS")).unwrap();
    l.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn module(text: &str) -> Result<wasmi::Module, Refusal> {
    run::translate(&wat::parse_str(text).unwrap())
}

fn reader(prefix: &str, body: &str) -> String {
    format!(
        r#"(module {prefix} (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func $f (export "outlines_1") (param i32 i32) (result i64) {body}))"#
    )
}

#[test]
fn p_steps_per_second() {
    let caps = Caps {
        steps: 200_000_000,
        memory: 1 << 20,
    };
    let m = module(&reader("", "(loop (br 0)) unreachable")).unwrap();
    let t = Instant::now();
    let r = run::answer_to(&m, caps, b"").unwrap_err();
    let dt = t.elapsed();
    println!(
        "PROBE steps: {r:?} 2e8 steps in {dt:?} => full cap 1e10 in {:?}",
        dt * 50
    );
    let m = module(&reader("(global $g (mut i32) (i32.const 0))",
        "(loop (global.set $g (i32.add (global.get $g) (i32.mul (local.get 0) (i32.const 3)))) (br 0)) unreachable")).unwrap();
    let t = Instant::now();
    let r = run::answer_to(&m, caps, b"").unwrap_err();
    let dt = t.elapsed();
    println!(
        "PROBE steps(arith): {r:?} 2e8 steps in {dt:?} => full cap 1e10 in {:?}",
        dt * 50
    );
    // memory.fill: how much fuel for a megabyte?
    let caps = Caps {
        steps: 200_000_000,
        memory: 512 << 20,
    };
    let m = module(&reader("", "(drop (memory.grow (i32.const 4000))) (loop (memory.fill (i32.const 0) (i32.const 1) (i32.const 262144000)) (br 0)) unreachable")).unwrap();
    let t = Instant::now();
    let r = run::answer_to(&m, caps, b"").unwrap_err();
    println!(
        "PROBE memory.fill loop: {r:?} 2e8 steps in {:?}",
        t.elapsed()
    );
}

#[test]
fn p_tables_are_not_capped() {
    for elems in [1_000_000u64, 50_000_000, 200_000_000] {
        let before = rss_kb();
        let text = format!(
            r#"(module (table {elems} funcref) (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#
        );
        let t = Instant::now();
        let r = module(&text).and_then(|m| run::answer_to(&m, CAPS, b""));
        println!(
            "PROBE table {elems}: {:?} in {:?}, rss before {before} kB",
            r.map(|v| v.len()),
            t.elapsed()
        );
    }
    // grown at run time, in a loop, with table.fill to touch it
    let text = r#"(module (table $t 1 funcref) (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64)
               (drop (table.grow $t (ref.null func) (i32.const 100000000)))
               (i64.extend_i32_u (table.size $t))))"#;
    let before = rss_kb();
    let m = module(text).unwrap();
    let t = Instant::now();
    let r = run::answer_to(&m, CAPS, b"");
    println!(
        "PROBE table.grow 1e8: {r:?} in {:?}; rss {before} -> {} kB",
        t.elapsed(),
        rss_kb()
    );
}

#[test]
fn p_memory_shapes() {
    let caps = CAPS;
    for (name, text) in [
        ("initial 1 GiB", r#"(module (memory (export "memory") 16384)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#.to_owned()),
        ("initial 512 MiB exactly", r#"(module (memory (export "memory") 8192)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0x1fffffff))"#.to_owned() + ")"),
        ("memory64", r#"(module (memory (export "memory") i64 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#.to_owned()),
        ("two memories", r#"(module (memory (export "memory") 1) (memory 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#.to_owned()),
        ("space is elsewhere", reader("", "(i64.const 0)").replace("(i32.const 0))\n", "(i32.const 65530))\n")),
        ("space at -1", reader("", "(i64.const 0)").replace("(result i32) (i32.const 0)", "(result i32) (i32.const -1)")),
        ("answer whole memory", reader("", "(i64.const 65536)")),
        ("answer one past", reader("", "(i64.const 65537)")),
        ("answer at end len 0", reader("", "(i64.const 0x0001000000000000)")),
        ("answer past end len 0", reader("", "(i64.const 0x0001000100000000)")),
        ("grow fails softly then answers", reader("", "(i64.extend_i32_u (memory.grow (i32.const 60000)))")),
        ("simd", reader("", "(drop (v128.const i64x2 0 0)) (i64.const 0)")),
        ("tail call", reader("", "(return_call $f (local.get 0) (local.get 1))")),
        ("wrong type of space", r#"(module (memory (export "memory") 1)
             (func (export "space") (param i64) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#.to_owned()),
        ("many locals deep", r#"(module (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func $f (export "outlines_1") (param i32 i32) (result i64) (local i64 i64 i64 i64 i64 i64 i64 i64)
                (call $f (local.get 0) (local.get 1))))"#.to_owned()),
        ("nan bits", reader("", "(i64.reinterpret_f64 (f64.div (f64.const 0) (f64.const 0)))")),
        ("nan bits neg", reader("", "(i64.reinterpret_f64 (f64.sqrt (f64.const -1)))")),
        ("nan payload kept", reader("", "(i64.reinterpret_f64 (f64.add (f64.const nan:0x4242) (f64.const 1)))")),
        ("f32 nan", reader("", "(i64.extend_i32_u (i32.reinterpret_f32 (f32.div (f32.const 0) (f32.const 0))))")),
    ] {
        let t = Instant::now();
        let before = rss_kb();
        let bytes = match wat::parse_str(&text) { Ok(b) => b, Err(e) => { println!("PROBE {name}: wat {e}"); continue } };
        let r = run::translate(&bytes).and_then(|m| run::answer_to(&m, caps, b"abcd"));
        let shown = match &r { Ok(v) => format!("Ok(len {})", v.len()), Err(e) => format!("Err({e:?})") };
        println!("PROBE {name}: {shown} in {:?} rss {before}->{}", t.elapsed(), rss_kb());
    }
}

#[test]
fn p_answers_that_lie() {
    use crate::answer;
    let w = |words: &[u32]| {
        words
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    let n = |x: i64| x.to_le_bytes().to_vec();
    let line = |glyphs: Vec<u8>| {
        let mut out = w(&[2, 4, 1000, 4, 4, 16, 5, glyphs.len() as u32]);
        out.extend(glyphs);
        out
    };
    let glyph = |gid: u32, s: u32, e: u32, contours: u32| {
        let mut g = w(&[gid, s, e]);
        for _ in 0..4 {
            g.extend(n(0));
        }
        g.extend(w(&[contours]));
        g
    };
    let text = "abc";
    // a letter is missing from the ranges: only "a" has a glyph
    let mut g = w(&[1]);
    g.extend(glyph(7, 0, 1, 0));
    println!(
        "PROBE answer short of letters: {:?}",
        answer::read(&line(g), text).map(|l| l.glyphs.len())
    );
    // ranges out of order, overlapping
    let mut g = w(&[3]);
    g.extend(glyph(7, 2, 3, 0));
    g.extend(glyph(7, 0, 2, 0));
    g.extend(glyph(7, 1, 3, 0));
    println!(
        "PROBE answer ranges jumbled: {:?}",
        answer::read(&line(g), text).map(|l| l.glyphs.len())
    );
    // no glyphs for a text with letters
    println!(
        "PROBE answer empty for text: {:?}",
        answer::read(&line(w(&[0])), text).map(|l| l.glyphs.len())
    );
    // a count of 4 billion glyphs with nothing behind it
    let t = Instant::now();
    println!(
        "PROBE answer count lies: {:?} in {:?}",
        answer::read(&line(w(&[u32::MAX])), text).map(|l| l.glyphs.len()),
        t.elapsed()
    );
    // fraction 16 with a huge number
    let mut g = w(&[1]);
    g.extend(w(&[7, 0, 3]));
    g.extend(n((1 << 53) - 1));
    g.extend(n(-(1 << 53) + 1));
    g.extend(n(0));
    g.extend(n(0));
    g.extend(w(&[0]));
    println!(
        "PROBE answer big numbers: {:?}",
        answer::read(&line(g), text).map(|l| l.glyphs[0].place)
    );
    // refusal 5 naming a character and place that agree, in a text that has it
    println!(
        "PROBE refusal 5: {:?}",
        answer::read(&w(&[1, 12, 5, 'b' as u32, 1]), text)
    );
    println!("PROBE refusal 1: {:?}", answer::read(&w(&[1, 4, 1]), text));
    println!(
        "PROBE refusal 7 whole: {:?}",
        answer::read(&w(&[1, 12, 7, 0, 3]), text)
    );
    println!("PROBE empty answer: {:?}", answer::read(&[], text));
    println!("PROBE tag 0: {:?}", answer::read(&w(&[0, 0]), text));
}

#[test]
fn p_the_answer_depends_on_the_request_alone() {
    static TEXTS: [&str; 6] = ["R2", "office", "سلام", "a\nb", "漢", ""];
    static FONTS: [&[u8]; 3] = [LATIN, ARABIC, LATIN.split_at(500).0];
    let (texts, fonts) = (&TEXTS, &FONTS);
    let first: Vec<_> = fonts
        .iter()
        .flat_map(|f| texts.iter().map(|t| outlines(&newest(), f, t)))
        .collect();
    // in reverse, after refusals, and on eight threads at once
    let again = move || {
        let mut all: Vec<_> = fonts
            .iter()
            .rev()
            .flat_map(|f| texts.iter().rev().map(|t| outlines(&newest(), f, t)))
            .collect();
        all.reverse();
        all
    };
    assert_eq!(first, again());
    let handles: Vec<_> = (0..8).map(|_| std::thread::spawn(again)).collect();
    for h in handles {
        assert_eq!(first, h.join().unwrap());
    }
    // the steps taken do not depend on what ran before: find the least cap that answers, twice
    let m = run::translate(crate::readers::find(&newest()).unwrap().file).unwrap();
    let req = run::request(LATIN, "office");
    let least = |m: &wasmi::Module| {
        let (mut lo, mut hi) = (0u64, 1u64 << 34);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            match run::answer_to(
                m,
                Caps {
                    steps: mid,
                    memory: CAPS.memory,
                },
                &req,
            ) {
                Ok(_) => hi = mid,
                Err(Refusal::Capped(_)) => lo = mid,
                Err(e) => panic!("{e:?}"),
            }
        }
        hi
    };
    let a = least(&m);
    let _ = run::answer_to(&m, CAPS, &run::request(ARABIC, "سلام"));
    let m2 = run::translate(crate::readers::find(&newest()).unwrap().file).unwrap();
    println!(
        "PROBE least steps for 'office' in Cantarell: {a}, again {}, fresh module {}",
        least(&m),
        least(&m2)
    );
}

#[test]
fn p_big_requests() {
    // a font of 100 MB of zeros, and of noise; a text of a megabyte
    let t = Instant::now();
    let big = vec![0u8; 100 << 20];
    println!(
        "PROBE 100MB zeros: {:?} in {:?}",
        outlines(&newest(), &big, "R").map(|l| l.glyphs.len()),
        t.elapsed()
    );
    let t = Instant::now();
    let long = "office ".repeat(20_000);
    let r = outlines(&newest(), LATIN, &long);
    println!(
        "PROBE 140kB text: {:?} in {:?} rss {} kB",
        r.map(|l| l.glyphs.len()),
        t.elapsed(),
        rss_kb()
    );
    let t = Instant::now();
    let long = "a\u{301}".repeat(30_000);
    let r = outlines(&newest(), LATIN, &long);
    println!(
        "PROBE 30k marks: {:?} in {:?}",
        r.map(|l| l.glyphs.len()),
        t.elapsed()
    );
    let t = Instant::now();
    let long = "\u{301}".repeat(60_000);
    let r = outlines(&newest(), LATIN, &long);
    println!(
        "PROBE 60k marks on nothing: {:?} in {:?}",
        r.map(|l| l.glyphs.len()),
        t.elapsed()
    );
    let t = Instant::now();
    let long = "س".repeat(100_000);
    let r = outlines(&newest(), ARABIC, &long);
    println!(
        "PROBE 100k seen: {:?} in {:?} rss {} kB",
        r.map(|l| l.glyphs.len()),
        t.elapsed(),
        rss_kb()
    );
    let t = Instant::now();
    let long = "(".repeat(50_000);
    let r = outlines(&newest(), ARABIC, &("س".to_owned() + &long));
    println!(
        "PROBE 50k brackets after seen: {:?} in {:?}",
        r.map(|l| l.glyphs.len()),
        t.elapsed()
    );
}

#[test]
fn p_features_the_published_reader_needs() {
    use wasmi::{Config, Engine, Module};
    let file = crate::readers::find(&newest()).unwrap().file;
    let try_with = |name: &str, set: &dyn Fn(&mut Config)| {
        let mut config = Config::default();
        config
            .wasm_tail_call(false)
            .wasm_extended_const(false)
            .wasm_multi_memory(false);
        set(&mut config);
        let ok = Module::new(&Engine::new(&config), file)
            .map(|_| ())
            .map_err(|e| e.to_string());
        println!("PROBE reader without {name}: {ok:?}");
    };
    try_with("(nothing more off)", &|_| {});
    try_with("bulk memory", &|c| {
        c.wasm_bulk_memory(false).wasm_reference_types(false);
    });
    try_with("reference types", &|c| {
        c.wasm_reference_types(false);
    });
    try_with("multi value", &|c| {
        c.wasm_multi_value(false);
    });
    try_with("sign extension", &|c| {
        c.wasm_sign_extension(false);
    });
    try_with("saturating float to int", &|c| {
        c.wasm_saturating_float_to_int(false);
    });
    try_with("mutable global", &|c| {
        c.wasm_mutable_global(false);
    });
    try_with("floats", &|c| {
        c.floats(false);
    });
}

#[test]
fn p_nan_is_one_pattern() {
    let store = |expr: &str| {
        let text = format!(
            r#"(module (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func (export "outlines_1") (param i32 i32) (result i64) (f64.store (i32.const 0) {expr}) (i64.const 8)))"#
        );
        let m = run::translate(&wat::parse_str(text).unwrap()).unwrap();
        run::answer_to(&m, CAPS, b"").map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    };
    for expr in [
        "(f64.div (f64.const 0) (f64.const 0))",
        "(f64.sqrt (f64.const -1))",
        "(f64.add (f64.const nan:0x4242) (f64.const 1))",
        "(f64.neg (f64.div (f64.const 0) (f64.const 0)))",
        "(f64.sub (f64.const inf) (f64.const inf))",
        "(f64.promote_f32 (f32.const nan:0x1234))",
        "(f64.copysign (f64.const nan:0x4242) (f64.const -1))",
    ] {
        println!("PROBE nan {expr}: {:x?}", store(expr));
    }
}
