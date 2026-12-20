## The question: three readers that say what a span's end owns by an instrument of their own

C5's end rule (the curve × face clause of `crates/geom-brep/README.md`; its code home `geom_brep::curve_pair::Span::place_root` in `crates/geom-brep/src/curve_pair/span.rs`, "The end rule") gives a root to a span's end only where a run decided on the object joins them, and `curve_face::cross` now answers such a root as the end's own (PR 7920, `one-end-rule-for-every-lane`, and since then PR 9591's three-valued run reading, `curve_face::carrier_distance::RunReading`).

Three readers outside that home still decide what an end owns, each by its own premise:
- `topo::boolean::factored_crossing::plane_reads`, the line arm against an equal cylinder pair's bisector planes: an end whose `plane_side` reads `Zero` is taken as the line's meeting with the plane, with no check that it agrees with the run certificate `cross` read for the carrier's end.
- `topo::boolean::reduce::end_owned_tangencies`: sets aside a tangency window of `cross`'s refusal reaching an end whose vertex reads on the face, where the conic's belly across the plane is decided within the band's zero; its premise (the vertex's record) differs from the face reading's guard (`face_reading::run_clear_of_boundary`, the boundary clear of the run).
- `topo::splitting::classify::edge_roots` / `window_at_an_end`: reads a placement window as a vertex's because the vertex is recorded on the split plane, reading no run.

Since the end rule landed, each is reached only on what the run certificate did not certify. What needs deciding: what each of these readers should be in the final state of the code (or whether it should exist), so that what an end owns has one statement. Whether the three are one question or several is part of the answer. The rows are evidence about the code; where they point is yours to find.

Where to look:
- `work/splice/the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments.md` and `work/splice/the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule.md` (the rows, written before PR 9591 landed: check what they say against the tree), and `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md` for the run reading's current state.
- `crates/topo/src/boolean/factored_crossing.rs`, `crates/topo/src/boolean/reduce.rs`, `crates/topo/src/boolean/face_reading*.rs`, `crates/topo/src/splitting/classify.rs`, `crates/geom-brep/src/curve_face/cross.rs`, `crates/geom-brep/src/curve_face/carrier_distance.rs`, `crates/geom-brep/src/curve_pair/span.rs`; `python3 scripts/work.py territory --files -` says which programs share these files.
