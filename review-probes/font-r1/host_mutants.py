#!/usr/bin/env python3
"""Reviewer probe: host mutants of crates/text-outlines, each run against the unit's own tests."""
import subprocess, sys, os
ROOT = os.path.expanduser("~/.local/share/cad-work/review-font-r1/cad")
A, R, RD = "crates/text-outlines/src/answer.rs", "crates/text-outlines/src/run.rs", "crates/text-outlines/src/readers.rs"
M = [
 ("H1 a tag may come twice", A, "if tag <= last {", "if tag < last {"),
 ("H2 a refusal need not be alone", A, "let alone = answer.len() == field.rest.len() + 8;", "let alone = true;"),
 ("H3 any fraction", A, "units_per_em == 0 || fraction > 16", "units_per_em == 0 || fraction > 31"),
 ("H4 any size of number", A, "(count.unsigned_abs() < 1 << 53)", "(count.unsigned_abs() < u64::MAX)"),
 ("H5 a contour need not close", A, "(end == start).then_some", "(end == start || true).then_some"),
 ("H6 an empty range of letters", A, "(!letters.is_empty()).then_some(from)", "Some(from)"),
 ("H7 a place at the end of the text", A, "self.text.get(at..)?.chars().next().map(|_| at)", "self.text.get(at..).map(|_| at)"),
 ("H8 capitals of any height", A, "Some(height).filter(|&height| height > 0.0).map(Some)?", "Some(height)"),
 ("H9 units per em 0", A, "units_per_em == 0 || fraction > 16", "fraction > 16"),
 ("H10 bytes after a field's content", A, "read(&mut self).filter(|_| self.rest.is_empty())", "read(&mut self)"),
 ("H11 refusal 5 for a character that is not there", A, "(self.text[at..].starts_with(character))", "(true)"),
 ("H12 the fraction is ignored (always 2^-16)", A, "let unit = 1.0 / f64::from(1u32 << fraction);", "let unit = 1.0 / 65536.0;"),
 ("H13 refusal codes 1 and 2 pass as NotAFont", A, "3 => Refusal::NotAFont,", "1..=3 => Refusal::NotAFont,"),
 ("H14 degree 4 read as a cubic", A, "3 => self.points().map(Segment::Cubic),", "3 | 4 => self.points().map(Segment::Cubic),"),
 ("H15 a contour with no segments", A, "let end = match *segments.last()? {", "let end = match *segments.last().unwrap_or(&Segment::Line(start)) {"),
 ("H16 request as large as the cap", R, ".filter(|_| request.len() < caps.memory)", ".filter(|_| true)"),
 ("H17 no cap on depth set", R, ".set_max_recursion_depth(DEPTH)\n", "\n"),
 ("H18 a start function may run", R, ".allow_start_fn(false)\n", "\n"),
 ("H19 lazy translation", R, "CompilationMode::Eager", "CompilationMode::Lazy"),
 ("H20 growth past the cap is not told as memory", R, "Some(TrapCode::GrowthOperationLimited) => Refusal::Capped(Cap::Memory),\n", ""),
 ("H21 growth past the cap fails softly", R, ".trap_on_grow_failure(true)", ".trap_on_grow_failure(false)"),
 ("H22 tail calls, extended const and multi memory allowed", R, ".wasm_multi_memory(false)\n            .wasm_tail_call(false)\n            .wasm_extended_const(false);", ";"),
 ("H23 any hash runs the newest reader", RD, ".ok_or(Refusal::ReaderNotPublished { reader: *id })", ".or(PUBLISHED.last()).ok_or(Refusal::ReaderNotPublished { reader: *id })"),
 ("H24 the answer's length is not checked against memory (clamped)", R, "memory.data(&store).get(at..at.saturating_add(len));", "{ let d = memory.data(&store); let a = at.min(d.len()); d.get(a..a.saturating_add(len).min(d.len())) };"),
 ("H25 the value stack cap is not set", R, ".set_max_stack_height(DEPTH_BYTES)\n", "\n"),
 ("H26 fuel is 10x the cap", R, "store.set_fuel(caps.steps)", "store.set_fuel(caps.steps.saturating_mul(10))"),
 ("H27 the memory cap is 4x", R, ".memory_size(caps.memory)", ".memory_size(caps.memory * 4)"),
 ("H28 the request's text length is written as 0-extended font length order swapped", R, "[(FONT, font), (TEXT, text.as_bytes())]", "[(TEXT, text.as_bytes()), (FONT, font)]"),
 ("H29 glyph order reversed by the host", A, "let glyphs = glyphs.all(|glyphs| glyphs.list(Reader::glyph))?;", "let mut glyphs = glyphs.all(|glyphs| glyphs.list(Reader::glyph))?; glyphs.reverse();"),
 ("H30 capital height dropped", A, "capital_height,\n        glyphs,", "capital_height: capital_height.filter(|_| false),\n        glyphs,"),
]
only = sys.argv[1:]
env = dict(os.environ, CARGO_TARGET_DIR="/home/user/review-font-r1-target", CARGO_INCREMENTAL="0")
for name, path, old, new in M:
    if only and name.split()[0] not in only: continue
    p = os.path.join(ROOT, path); src = open(p).read()
    if src.count(old) != 1: print(f"{name}: PATTERN x{src.count(old)}", flush=True); continue
    open(p, "w").write(src.replace(old, new))
    try:
        r = subprocess.run(["cargo", "test", "-p", "text-outlines", "--release", "--lib", "--", "tests::"], cwd=ROOT, env=env, capture_output=True, text=True, timeout=900)
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out: v = "DID NOT COMPILE: " + [l for l in out.splitlines() if l.startswith("error")][0]
        elif r.returncode == 0: v = "SURVIVED"
        else: v = "killed by " + ", ".join(sorted(l.split()[1].replace("tests::", "") for l in out.splitlines() if l.startswith("test ") and "FAILED" in l))
    finally:
        open(p, "w").write(src)
    print(f"{name}: {v}", flush=True)
