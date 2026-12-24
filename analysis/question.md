## The question: an event on a joined run, between a root and the span's end, that the face's boundary makes

C5's end rule (the curve × face clause of `crates/geom-brep/README.md`; code home `geom_brep::curve_pair::Span::place_root`, "The end rule" in `crates/geom-brep/src/curve_pair/span.rs`) gives a root to a span's end where a run decided on the other object joins them, and `curve_face::cross` answers such a root as that end's meeting (`OnSpan::Joined`), never as a meeting at the root's own place. Since PR 9688 the face reading in `topo` keeps such a joined root the end's.

The face is a trimmed piece of its carrier. On a joined run, between the root and the end, the face's boundary can cut across: the span passes over one of the face's edges while it stays within the band of the carrier. Today the face reading reads such a run in two ways by its orientation: where the root lies on the face and the end off it, it refuses as unbuilt; where the root lies off the face and the end on it, it answers the end vertex's and reads nothing between. The row `work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md` (P1, `design: true`) records what was measured; it is evidence about the code, and where it points is yours to find.

What needs deciding: what a span meeting a face so, along a joined run the face's boundary crosses, is in the final state of the code (what events the boolean should see, which reading owns them, and how the two orientations relate), so that the answer is one statement and does not depend on which side of the boundary the root falls.

Where to look:
- The row above, and the C5 clause and its "Not yet" in `crates/geom-brep/README.md`.
- `crates/topo/src/boolean/face_reading.rs` (`walk_joined`, `joined_on_face`, `RUN_PAST_THE_BOUNDARY`), `crates/topo/src/boolean/stretch_reading.rs` (`RunRead::toward_end`, the boundary pass), `crates/topo/src/boolean/reduce.rs` and its `end_rule_rows`, `crates/geom-brep/src/curve_face/cross.rs`, `crates/geom-brep/src/curve_pair/span.rs`; and how the boolean reads an edge of one operand against the other operand's faces (the boundary's own sweep) in `crates/topo/src/boolean/`.
- `python3 scripts/work.py territory --files -` says which programs share these files.
