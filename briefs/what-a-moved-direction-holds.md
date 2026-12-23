# Design fork: what a moved direction holds, and what a moved line's parameter is

You are one of the designers. Read `docs/prompts/designer.md` in full first; it binds you. This is the problem, not a list of answers: the options are yours. Nothing below is a finding until you have checked it.

**Read the tree at `df09918427`** (branch `oneround/frame-rotation`, PR 9031), not at main. That PR builds what Ev approved for frames in PR 9007 and is in its last fixes, so it is the tree this answer lands on. The approved text is "A stored frame" and "Re-posing, never charging" in `crates/geom-core/README.md`'s "Float rounding".

## The setting

A direction is stored as a `UnitVec3`: three `f64`s whose length is 1 to rounding. A rigid motion of a body multiplies each stored direction by its rotation, and the product's rounding moves the length a little further from 1.

Two things happen then.

1. **A size of rounding decides what is stored.** `UnitVec3::measured` compares how far the image's squared length stands from 1 with `rounding_charge`, a written bound on rounding. Within it the image keeps its bits. Past it, and within `√ε`, the image is divided by its length. Past that it is poison. Six doors read this: `through_isometry`, `half_turned`, `checked`, `held`, `stated` and `kept_or_squared`, with callers in topo, geom-brep, sweep, editor-core and step-import. For an enclosure scalar the same function keeps or refutes a box.

2. **The length divided by is handed on.** A line is a point plus its parameter times its direction, so its parameter is arc length. Where a moved line's direction was divided by its length, `map_carrier_stretched` (`topo/src/transform.rs`) multiplies the line's parameter by that length, and with it the edge's span, its stated chart images and its pcurve rows. A row that cannot be restated is dropped and derived again. Everywhere else the factor is exactly 1, and every other curve keeps its parameter under a motion. `carrier_at` returns the same factor to readers that move a carrier and not its body.

Ev ruled in PR 8299 (merged 2026-12-15) that at `f64` nothing holds, combines or decides a rounding bound, and that a charge goes when its site is re-posed. Both steps above look like what that rules out. For frames, PR 9007 then settled the matching question: a stored frame means the rotation nearest its axes, a product takes one step toward that rotation, and a mint that rounds nothing stores what it computed. A direction on its own has no such statement.

## What needs deciding

What a stored direction means at `f64` and at an enclosure scalar, what an operation that moves one stores, and what a line's parameter is before and after a motion. It has to say what becomes of each door above and of everything that reads the factor.

## Where to look

- `crates/geom-core/src/linalg/unit_vec.rs`: the module docs, `measured`, `SQUARING_REACH`, and every door on `UnitVec3`. `rigid_motion.rs` for what the frame does now, and `held::Axes`.
- `crates/topo/src/transform.rs`: the module docs, `map_carrier_stretched`, `carrier_at`, `map_isometry`. Follow `stretch` to its last reader: `PcurveCache::stretched`, `Pcurve::stretched`, `geom-brep/src/curve_face/stretch.rs`, `topo/src/boolean/stretch_reading.rs`, `session_box.rs`.
- `crates/topo/tests/a_rotation_squares_a_line_direction_how_often.rs` measures how often a rotation squares a direction.
- The callers of `checked` and `held`: for each kind of caller, what it holds and why it asks. `designer.md` §3 asks what breaks without a door before asking when it is safe.
- `docs/DESIGN.md`: `[simple.conditioned]`, `[one-way]`, `[unrepresentable]`, D9 on determinism, D4 on poison.
- The tracker row: `work/oneround/a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge.md`. It holds an unweighed lean from an earlier fork's designers; treat it as one more hypothesis.

## What to return

The report `designer.md` §5 asks for, at most 150 lines, on a branch of your own named `oneround/design-direction-<your session's short id>`, as `design/what-a-moved-direction-holds/round-1.md`. Push it and send me the branch, the commit and your recommendation in at most 15 lines. Measure where a claim turns on a number; probes stay on your branch. Change no code, open no PR, comment nowhere on GitHub.

Another designer works from this same statement. Do not look for their report, nor read any branch under `analysis/design-fork/` or `analysis/reviewer-compare/`. Name no model anywhere, and put no Co-Authored-By trailer in your commits.
