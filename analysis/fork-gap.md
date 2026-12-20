## The question: what an end is owed when the band reads its run in its gap

C5's end rule (the curve × face clause of `crates/geom-brep/README.md`; its code home `geom_brep::curve_pair::Span::place_root` in `crates/geom-brep/src/curve_pair/span.rs`, "The end rule") gives a root to a span's end only where a run decided on the surface joins them. Since PR 9591 a run of a carrier against a surface reads three ways (`curve_face::carrier_distance::RunReading`: on, off, uncertified, plus unread where the surface has no distance), and `curve_face::cross::place_by_runs` places a root twice, an uncertified run read once as joined and once as not, refusing typed where the two places differ.

One case still reads two-valued: a run with an end in the band's gap that its pieces did not certify is read `Off`, which `RunReading::Off`'s own doc says "decides nothing about the run" (`carrier_distance::run_within_reading`, the arm that names the row below). On the 864-arc battery 17 rows are of this kind: arcs whose start lies in the band's gap. They keep the answer they had before PR 9591.

What needs deciding: what such an end is owed, and by whom, so that the reading is honest about what it decided. The issue is evidence about the code; where it points (the band's gap, the run reading, the end rule, or the door that reads it) is yours to find.

Where to look:
- `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md` (the row; its "What would close it" is its filer's notes at filing time, evidence and not a menu) and its closed parent `work/splice/a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting.md`.
- `crates/geom-brep/src/curve_face/carrier_distance.rs` (`RunReading`, `run_reading`, `run_within_reading`, `RUN_BUDGET`), `crates/geom-brep/src/curve_face/cross.rs` (`place_by_runs`, `place_past`), `crates/geom-brep/src/curve_pair/span.rs`, and wherever the band's zero, gap and escalation are defined (`Band`).
- The battery: `analysis/oneround/conic-distance-walk/cdw_edge_pos.rs` on branch `oneround/conic-distance-walk-wip-alt-probe` (`git fetch --depth=5 origin oneround/conic-distance-walk-wip-alt-probe`, then read it with `git show FETCH_HEAD:<path>`).
