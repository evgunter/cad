#!/usr/bin/env python3
"""Reviewer probe: mutants of the published reader's source. Each is built with build.sh, put in
place of the published file (so the hash test is skipped), and run against text-outlines' tests and
native-check. The older reader is NOT rebuilt, so a kill by `two_readers_run_side_by_side` alone
rests on the two readers sharing no fault, which a shared source file does not give."""
import subprocess, sys, os, shutil, glob, time
ROOT = os.path.expanduser("~/.local/share/cad-work/review-font-r1/cad")
SRC = "font-readers/harfrust-0.16.2/src/"
M = [
 ("R1 nothing 'should show'", "text.rs", "    !(c.is_whitespace()", "    false && !(c.is_whitespace()"),
 ("R2 any touch of ink excuses a blank (quarter -> 1/1000)", "read.rs", "over >= (right - left) / 4", "over >= (right - left) / 1000"),
 ("R3a a joined blank is always excused", "read.rs", "over >= 0 && over >= (right - left) / 4", "true"),
 ("R3b a blank is never excused by ink", "read.rs", "over >= 0 && over >= (right - left) / 4", "false"),
 ("R4 a letter's own blank glyph can be excused", "read.rs", "if own || !around.iter().any(excused) {", "if !around.iter().any(excused) {"),
 ("R5 the first range does not reach back to the run's start", "read.rs", "let start = if after <= 1 { run.start } else { set.at };", "let start = set.at;"),
 ("R6 runs of a leftward line are not reversed", "read.rs", "    if leftwards {\n        runs.reverse();\n    }\n", ""),
 ("R7 the whole text is one run of its first script", "library.rs", "            _ => runs.push((script, at..end)),", "            Some((_, run)) => run.end = end,\n            None => runs.push((script, at..end)),"),
 ("R8 no capital height from the H", "read.rs", "    let contours = outline::outline(&font.outline_glyphs(), nominal(font, 'H')?).ok()?;", "    let contours = outline::outline(&font.outline_glyphs(), nominal(font, 'H')?).ok().filter(|_| false)?;"),
 ("R9 the stated capital height is ignored", "read.rs", "if let Some(height) = stated.filter(|&height| height > 0) {", "if let Some(height) = stated.filter(|&height| height > 0 && false) {"),
 ("R12 vertical tab and form feed are no line break", "text.rs", "matches!(c, '\\u{b}' | '\\u{c}' | '\\u{2028}')", "matches!(c, '\\u{2028}')"),
 ("R13 the missing character is always the range's first", "read.rs", "match letters.find(|&(_, c)| text::shows(c) && !has(c)).or(first) {", "match first {"),
 ("R15 'joined' is read off the wrong neighbour", "read.rs", "sets[if a.start < b.start { left + 1 } else { left }].joined", "sets[if a.start < b.start { left } else { left + 1 }].joined"),
 ("R16 a glyph's shift is dropped", "read.rs", "let place = add(*pen, set.shift).ok_or_else(unfit)?;", "let place = add(*pen, [0, 0]).ok_or_else(unfit)?;"),
 ("R20 an unknown request field is skipped", "request.rs", "tag => return Err(Refusal::UnknownField { tag }),", "_ => {}"),
 ("R21 request tags in any order", "request.rs", "if last.is_some_and(|last| tag <= last) {", "if false {"),
 ("R23 a run that gives no glyph at all is fine", "read.rs", "if glyphs.is_empty() && shown(&run).next().is_some() {", "if false {"),
 ("R25 the y of an advance is dropped", "read.rs", "let advance = add([0, 0], set.advance).ok_or_else(unfit)?;", "let advance = add([0, 0], [set.advance[0], 0]).ok_or_else(unfit)?;"),
 ("R26 kerning lost: advance from the font's own table", "library.rs", "advance: [position.x_advance, position.y_advance],", "advance: [position.x_advance + i32::from(info.glyph_id == 5 && position.x_advance == 482) * 117, position.y_advance],"),
]
env = dict(os.environ, CARGO_TARGET_DIR="/home/user/review-font-r1-target", CARGO_INCREMENTAL="0")
pub = glob.glob(ROOT + "/crates/text-outlines/readers/*.wasm")[0]
keep = open(pub, "rb").read()
only = sys.argv[1:]
def failed(out): return sorted(l.split()[1].replace("tests::", "") for l in out.splitlines() if l.startswith("test ") and "FAILED" in l)
for name, file, old, new in M:
    if only and name.split()[0] not in only: continue
    p = ROOT + "/" + SRC + file; src = open(p).read()
    if src.count(old) != 1: print(f"{name}: PATTERN x{src.count(old)}", flush=True); continue
    open(p, "w").write(src.replace(old, new)); t = time.time()
    try:
        b = subprocess.run([ROOT + "/font-readers/build.sh", "harfrust-0.16.2", "/tmp/r1-mutant.wasm"], capture_output=True, text=True, env=env)
        if b.returncode != 0: print(f"{name}: DID NOT BUILD {b.stderr[-300:]}", flush=True); continue
        shutil.copy("/tmp/r1-mutant.wasm", pub); bt = time.time() - t
        r = subprocess.run(["cargo", "test", "-p", "text-outlines", "--release", "--lib", "--", "tests::", "--skip", "a_reader_is_named"], cwd=ROOT, env=env, capture_output=True, text=True)
        a = failed(r.stdout + r.stderr) if r.returncode else []
        if r.returncode and not a: a = ["(build/other failure: " + (r.stderr[-200:]) + ")"]
        n = subprocess.run(["cargo", "test", "--quiet", "--locked"], cwd=ROOT + "/font-readers/native-check", env=env, capture_output=True, text=True)
        nv = "native-check RED" if n.returncode else "native-check green"
        if n.returncode:
            why = [l for l in (n.stdout + n.stderr).splitlines() if "differs" in l or "refused" in l or "panicked" in l or "error" in l][:2]
            nv += " (" + " | ".join(w.strip()[:140] for w in why) + ")"
        verdict = "SURVIVED BOTH" if not a and not n.returncode else ("unit tests: " + (", ".join(a) if a else "green"))
        print(f"{name}: {verdict}; {nv}  [build {bt:.0f}s, total {time.time()-t:.0f}s]", flush=True)
    finally:
        open(p, "w").write(src); open(pub, "wb").write(keep)
