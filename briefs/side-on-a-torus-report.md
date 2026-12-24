SIDE ON A TORUS READY 73950af665
Branch `embed/a-torus-faces-side-is-read-in-milliseconds`, from 7c7df848727. No PR opened. ONE CRITERION IS MISSED: at 2 m the body takes 2.06 times its time with the ask off, not 2.

THE THREE ANSWERS
1. The 0.5 s is the path walk: an undecided station tries all 100 paths, and nearly all of that time goes to crossing the splines.
2. Undecided because a parallel leg beside the top circle was read as running along it (1.1e-8 m off it, but 1e-14 m off its plane), and the meridian passed the corner in band. The stations stood 11 to 33 times the placing band off the trim.
3. Yes, `course` and `head_to` ask the same 4 places.

WHAT CHANGED
- `region.rs`: `Round::clear_of`, the hook ruling legs already had. A circle edge about the leg's own axis is no meeting where the distance between the two circles (`circles_apart`, a bound from below) is decided past the band. In `region.rs`, so cone, cylinder and sphere legs have it too. No new certificate, and a side means what it did.
- `clearance.rs`: `RegionMemo::side` answers a repeated station from the memo.
- `schedule` split out of `walk`, for the row that counts paths.

TIMES, on the hunt tree (it also has 10430's budget and 10484), seconds
body                       | before | now  | off  | now/off
iodonutz-across-off+ 20 mm | 69.7   | 10.1 | 7.4  | 1.35
iodonutz-across-off& 20 mm | 90.5   | 17.1 | 13.8 | 1.24
iodonutz-across-off+ 2 m   | 225    | 27.4 | 13.3 | 2.06
The 2 m pair ran alone, the 20 mm ones beside other runs. "Before" is from the earlier runs.

WHY 2.06: 26 of the 120 sides there still take 0.1 to 1.0 s, so not every side is in milliseconds. They are decided, after 13 to 50 paths, beside a corner, and each path meets the same first leg with every spline again (27 ms a meeting at 2 m). Keeping those would need a recording spliced onto more than one attempt, and `k_stats::Detached` refuses that by design. I did not change that here. Filed: `a-walk-meets-its-first-legs-again-for-every-path` (P2).

THE COMPARISON, old reading against new, in separate processes: 62,880 answers of `curved_face_containment`, 33 bodies, random stations from 1e-9 m off each edge out to half the body's size, at two bands.
- Answers by surface: torus 22,080, cylinder 33,000, sphere 5,760, cone 2,040. Edges: circle, ellipse, line, spiric, closed spline; seams wherever a face has them.
- 0 sides differ, 0 decided answers lost, 144 refusals now answered, all Out, all on tori.
- A gap: every spline there is stored as a closed one (`Periodic`). None is stored open.

ROWS
- `a_point_past_the_crest_beside_a_corner_reads_its_side_at_once`: `RayExhausted` before; now Out, and by the fifth path (the work counted).
- `a_parallel_edge_is_read_by_its_distance_from_a_parallel_leg` REPLACES `a_plane_tangent_along_an_edge_escalates_in_band`, which held the defect: it wanted an escalation of two circles 7e-5 m apart. In band by distance still escalates, and the row now reads that at the equator.
- `two_circles_are_never_nearer_than_they_are_said_to_be`.
- `KEPT_TORUS` 28 to 29: queries at the band's edge where the chart frames differ. One left, since every frame now answers it. Two came in that every frame refuses, before and now, by different margins. No answer lost.
The memo has no row of its own.

RUN
- topo `ci`: 6109 passed, and clippy of topo with all features and targets clean, both at bb64b0f278 (all the code).
- 74 slow topo rows of the region, containment, path and part-distance modules: 73 passed, `KEPT_TORUS` red. After its re-count, on the final head: 40 passed, every `torus_region` row among them.
- sweep `ci`: 3009 passed. fmt and `work.py lint` clean.

THE LATHE ROW: not the same cost. Its donut-first difference at 1e-12: 141 s old, 139 s new, on my copy of the body, whose donut is parted otherwise than the row's. Written into the row.

NOT RUN: sweep's slow rows, `mesh` and `editor-core`, other eps rows of topo and sweep, hosted CI, origin/main merged in, the 186 families and the rest of the inner/outer donut on this cure.

Filed: `a-parallel-beside-the-crest-is-read-as-running-along-it` (P1, the defect), and the P2 above.
