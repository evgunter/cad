#!/usr/bin/env python3
"""Applies one mutant of the review to the working tree (`git checkout --`
the two files to take it off). Each replaces one string, which must occur
once."""
import sys

PAIR = "crates/geom-brep/src/curve_pair.rs"
POSE = "crates/geom-brep/src/curve_pair/pose.rs"
SPAN = "crates/geom-brep/src/curve_pair/span.rs"
MUTANTS = {
    # An end read on both spans again, as the base read it (the probe's
    # switch, set).
    "base": (PAIR, "AtomicBool::new(false);", "AtomicBool::new(true);"),
    # The ends that the caller names as shared, taken from the other span's
    # column.
    "vertices": (
        POSE,
        "vertices.iter().map(|v| if of_second { v.1 } else { v.0 })",
        "vertices.iter().map(|v| if of_second { v.0 } else { v.1 })",
    ),
    # The chord between a span's two ends read, and its record dropped: an
    # undecided chord no longer stays on the record.
    "quiet": (
        SPAN,
        "            let read = decide_reported(SpanRead::EndChord, chord, band);\n            if read.is_ok_and(|read| read.sign == Sign::Zero) {\n                return Hit::End(SpanEnd::Start);",
        "            let (read, record) = k_stats::detached(|| decide_reported(SpanRead::EndChord, chord, band));\n            k_stats::supersede(record, \"mutant\");\n            if read.is_ok_and(|read| read.sign == Sign::Zero) {\n                return Hit::End(SpanEnd::Start);",
    ),
    # The chord asked of the start too: the answer is the same, and the
    # record holds one reading more.
    "both": (SPAN, "        if which == SpanEnd::Stop {\n            let chord", "        if true {\n            let chord"),
    # The chord read only where the end is on the other span (a change the
    # review asks about, not a defect planted): what pins the record of a
    # stop that meets nothing?
    "lazy": (
        PAIR,
        """            if of_second {
                both(contact(a, at.ta), Ok(Some(b.own_end(end, band))))
            } else {
                both(Ok(Some(a.own_end(end, band))), contact(b, at.tb))
            }""",
        """            if of_second {
                match contact(a, at.ta) {
                    Ok(None) => Ok(None),
                    on_a => both(on_a, Ok(Some(b.own_end(end, band)))),
                }
            } else {
                match contact(b, at.tb) {
                    Ok(None) => Ok(None),
                    on_b => both(Ok(Some(a.own_end(end, band))), on_b),
                }
            }""",
    ),
    # The end's own side asked of the other span: its chord, and not the
    # span's that holds the end.
    "wrongspan": (
        PAIR,
        "                both(contact(a, at.ta), Ok(Some(b.own_end(end, band))))\n            } else {\n                both(Ok(Some(a.own_end(end, band))), contact(b, at.tb))",
        "                both(contact(a, at.ta), Ok(Some(a.own_end(end, band))))\n            } else {\n                both(Ok(Some(b.own_end(end, band))), contact(b, at.tb))",
    ),
}
path, old, new = MUTANTS[sys.argv[1]]
text = open(path).read()
assert text.count(old) == 1, (sys.argv[1], text.count(old))
open(path, "w").write(text.replace(old, new))
