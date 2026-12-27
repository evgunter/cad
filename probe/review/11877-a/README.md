# Review A of PR 11877: probes (never merged)

`crates/topo/src/boolean/probe.rs` and the calls to it (pinch.rs, mod.rs) hold
an oracle for a face's arcs, a trace of each vertex pair, and mutants that
`PINCH_MUTANT=1..9` switches on. This crate, outside the workspace, hunts over
the public API:

- `bin/hunt <cone|shear|pair|three|twice|spin> <lo> <hi>`: plane faces;
- `bin/curved <layer|through|horn|thrice|wall|wall2> <lo> <hi>`: arcs, round walls;
- `bin/boxes [pose,..] [widest half]`: a box's whole record against its members';
- `tests/pinch_rows.rs`: rows, the last red at c0d6db2a8b9;
- `cmp.py`, `sum.py`, `link.py`, `pairs.py`: read the output; `table.py`: `ends_by` against angles.
