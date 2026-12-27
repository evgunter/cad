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

**The delta at 5c43756ba3b**: the probe is ported to it. `curved` has the
families `horns` (two horns) and `along` (an edge of `b` along the first
piece's); `bin/hornbox` moves a horn over a box (about 9 minutes a box, and
the operand does not build). New mutants: 10 the bends swapped, 11 every tie a
full turn, 12 `bends_apart` false, 13 a run asked no crossing along its arc,
14 a face that did not read left to its corners, 15 and 16 a kept edge along a
horn's ray off the face, or refused. Unnamed unions left: `horn` 51, `along` 1394.
