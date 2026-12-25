# PR 11148: moving edges, and the fix at c42461303c

**Verdict on the fix: APPROVE. No wrong side on either head.** MINOR 1 is closed, and so are NOTES 2 and 3. One of your two mutants stays green (NOTE A). No hunt reached the hole itself: no answer ever superseded an open ring, on the old head either.

## The hunt with moving edges
One parameter moves one number of the face, its cut vertices, the whole boundary, or every number at its own speed. The query point moves with it or stands still. All at `Interval`, on a sphere, torus, cylinder and cone. *Wide*: half-widths 1e-9 to 1e-2. *Tight*: every face has two sides or short edges with ends 8 to 25 ε apart (some 1000 ε), and half-widths 3e-10 to 1e-7.

| | points | answers by paths alone | of those, nothing open after superseding | rings left open | rings superseded | wrong |
|---|---|---|---|---|---|---|
| old head, wide (6 runs) | 23,952 | 99,084 | 6,081 | 0 in the one run that counted | 0 | **0** |
| old head, tight (5 runs) | 18,828 | 124,787 | 15,732 | 759 | **0** | **0** |
| new head, wide (2) and tight (3) | 12,456 | 77,026 | 7,433 | 253 | 0 | **0** |

- **It can fail:** ignoring windows gives 577 to 691 wrong a surface on the old head, and 814 on the ruled faces on the new one.
- **Fixed edges, new head:** 2,412 points, 0 wrong. At `f64`, old reading against new in one process: no answer moved, no refusal changed.
- **Limits:** in five of the six wide runs on the old head, about a third of the faces were lost to my fixture (an arc whose turn does not certify). In the later runs such faces are read by their paths alone, not by the whole door. The heads were run for a set time, so equal seeds do not mean equal samples.

## Why the hole is not reached
So the old head shows no wrong side, but the case you asked about, a ring superseded beside an answer, never came up. **I cannot tell you the old head was right there, only that I could not get there.** All 1,012 open rings were on ruled faces.

BY-INSPECTION, `likely`: it may be out of reach for these edges. A spline edge's ends are not read by `owed_ends` against a surface with no distance, and a circle or a line crosses a plane at most twice. For an open ring, both ends stand about Kε apart with one held. A window elsewhere on that edge then needs the second root to be unreadable too, which puts both roots by the ends, and that is a near-tangency the pose takes first. I did not work it through for a circle against a sphere. The fix is still right: it costs nothing I could measure, and the premise no longer hangs on that argument.

## Mutants on the new head
`topo`'s region and ray rows: 217 pass unmutated. `geom-brep`'s end, ring and co-surface rows: 88 pass.

| mutant | result |
|---|---|
| only a path's first windowed record held | **red**: `a_path_that_answers_keeps_nothing_its_windows_left_open` (green before) |
| the farthest crossing named | **red**: 44 rows, four of them `ray_walk`'s own. This confirms what I had only read |
| `open_end` ignored where the record is held (equal to always false) | **red**: `an_end_left_open_outside_every_window_stays_on_the_record` |
| `open_end` true for a decided ring | **green in both crates' rows** |

## NOTES
- **A. No row I ran sees a decided ring told as open.** DEMONSTRATED, `sure`. `an_end_whose_ring_is_open_is_told_beside_the_windows` says it is red "where a decided distance is told as open". Its three decided cases stand *past* the ring (`Ring::Out`), and none stands in it (`Ring::In`). A stop decided within Kε of the crossing, expecting no window and `false`, closes it. It costs certificates only. I did not run the driven rows under it.
- **B. Nothing tests the wiring between the two rows.** BY-INSPECTION, `likely`. One row reads `owed_ends`' return value; the other hand-builds the `MeetRefusal`. If `met` in `cross.rs` dropped the flag on the way to `CrossRefusal`, both would stay green. It is set by struct update in two places there, over constructors that write `false`.
- **C.** `carrier_distance.rs` takes `.ringed` and drops `.open`. BY-INSPECTION, `unsure` whether it matters: its distances stand on the record as before, and I did not follow who supersedes that record.

## Not run
`Sym`, whole suites, other ε, and `sweep`'s and `editor-core`'s driven rows on the new head. I read the fix's own commit in `geom-brep` and `topo`, not the merge of main under it.

On `review/rays-walk`: the hunt (`crates/topo/src/region/hunt.rs`, tight mode by `HUNT_TIGHT=1`), and `probe/rw-port-c42461303c.patch`, which puts it and the mutants on the new head.
