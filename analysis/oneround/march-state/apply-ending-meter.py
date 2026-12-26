#!/usr/bin/env python3
"""Adds the endings to the per-decision meter in a checkout (argv[1]) to
which `analysis/oneround/verdict-use/apply-meter.py` was applied first:
every SSI refusal rendered (`SsiError`'s `Display`) is tallied as
`ssi_refusal:<variant>`, and every ending read (`SsiError::ending`) as
`ssi_ending:<variant>` with the first words of the ending, through the
same per-test tally the decisions go to. Not product code: applied to
the base and the head alike, never committed to either."""
import sys

root = sys.argv[1]
k = root + "/crates/geom-core/src/k_stats.rs"
s = open(k).read()
assert "mod vu_meter {" in s, "apply verdict-use/apply-meter.py first"
s = s.replace("mod vu_meter {", "pub mod vu_meter {", 1)
s = s.replace("    pub(super) fn note(", "    pub fn note(", 1)
s += """
/// The meter's tally of a name made at run time (an ending's words).
pub fn vu_note_owned(name: String, outcome: &'static str) {
    use std::collections::HashSet;
    use std::sync::Mutex;
    static NAMES: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let interned = {
        let mut set = NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let set = set.get_or_insert_with(HashSet::new);
        match set.get(name.as_str()) {
            Some(n) => *n,
            None => {
                let n: &'static str = Box::leak(name.into_boxed_str());
                set.insert(n);
                n
            }
        }
    };
    vu_meter::note(interned, "ending", outcome);
}
"""
open(k, "w").write(s)

p = root + "/crates/geom-brep/src/ssi.rs"
s = open(p).read()
variant = """{
        let d = format!("{self:?}");
        let cut = d.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(d.len());
        d[..cut].to_owned()
    }"""
anchor = "        let reading = reading.into();\n        self.end(reading).render(reading)\n"
assert s.count(anchor) == 1, "SsiError::ending moved"
s = s.replace(anchor, """        let reading = reading.into();
        let rendered = self.end(reading).render(reading);
        let words: String = rendered.split_whitespace().take(6).collect::<Vec<_>>().join(" ");
        geom_core::k_stats::vu_note_owned(format!("ssi_ending:{}: {words}", %s), "Rendered");
        rendered
""" % variant)
anchor = "impl core::fmt::Display for SsiError {\n    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {\n"
assert s.count(anchor) == 1, "SsiError's Display moved"
s = s.replace(anchor, anchor + """        geom_core::k_stats::vu_note_owned(format!("ssi_refusal:{}", %s), "Rendered");
""" % variant)
open(p, "w").write(s)
