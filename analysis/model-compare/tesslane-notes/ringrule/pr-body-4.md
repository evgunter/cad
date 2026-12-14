**A loop's orientation is now the sign of the exact area of the polygon its points draw, and the rule "no ring of a face winds with its outer loop" has one home that both mesh lanes read before they fill.** Closes `work/tesslane/the-planar-lane-reads-no-ring-orientation.md` (P1) and `work/tesslane/shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation.md` (P3). Follows PR 8771, whose reviews found the first.

## What was wrong

- **Two spellings of one rule.** The chart lane refused loops wound against each other up front (`trimmed::trim_orientation`). The planar lane had no such read; PR 8771 gave it a copy that only renamed a failed fill check. So a ring wound with its outer loop and lying outside it meshed on the planar lane (a square of area 16 came back with area 17).
- **The sign both spellings read could be rounding.** `planar::shoelace2` summed in floats about the chart's origin: each term is the size of the loop's distance from the origin squared, while the sum is the loop's area. The implementer stopped, as briefed, before putting an up-front read on that sum, and measured it: a plate [-700, 700]² with a round hole of radius 3e-6 down to 3e-8 near a far corner, 200 valid bodies through the public doors. With the up-front read on the old sum 58 of the 200 refuse `TrimLoopOrientation`; without it all 200 mesh.

## The change

- **`geom_brep::PolygonOrientation::of_polygon(&[[f64; 2]]) -> Option<Self>`** is the sign of the area of the polygon the float points draw, taken in exact arithmetic (`geom_core::exact::Expansion`; no new dependency). It answers every input:
  - **Inside a stated span it is exact.** Where every nonzero coordinate is at least 2⁻⁹⁶¹ times the largest, the sign is the true one and `None` means an area of exactly zero. The reviewer found no way either lane builds a chart polygon outside it.
  - **Past the span it never reads a wrong sign.** There a product's residual can fall under the least float; the read bounds what was lost and gives `None` where the sum does not clear that bound. The doc states the size: twice an area below n·2⁻¹⁵⁴⁴ times the largest coordinate squared may read as none, n being the number of points.
  - **It cannot overflow at any count** (the largest coordinate is scaled to 2⁴⁷⁶), and a coordinate that is not finite reads `None`.
- **Every reader in `mesh` goes through it**: `trim_orientation` (chart lane), the planar lane's new up-front ring read at the top of `planar::triangulate_chart`, and the planar winding flip (`outer == Some(Clockwise)`). `planar::shoelace2` is gone from `src`, and so is `PolygonOrientation::of_signed_area`, the door through which a float sum became an orientation.
- **`region::require_ring_against_outer`** is the rule's one home: `TrimLoopOrientation` where a ring winds as its outer loop does. The planar renaming PR 8771 added is gone.
- Docs in `region.rs`, `types.rs`, `trimmed.rs` and `planar.rs` say what is now true.

**How it got here.** My first ruling on the implementer's stop was to anchor the float sum at the loop's first point. The first review showed that this trades one defect for another: a ring that retraces itself has an area of exactly zero, and an anchored float sum gives it a sign (370 of 380 such rings). The second ruling replaced the float sum with the exact sign. Neither anchor is the definition; the exact area is.

## What it costs

One exact pass a loop a face. On the second head the implementer measured about 70 ns a point in release and the reviewer 0.42 µs in debug; the largest loop `mesh`'s ci set reads has 234,234 points. Neither was measured again after the read learned to answer past the span (one more pass over the points for the smallest magnitude). The ci set's wall time and the budget job's did not move measurably, so there is no float filter in front of it.

## What it leaves

- **Each lane keeps its own walk over the rings**, and they differ on a ring of no area: the planar lane fills it as its sides fall (a retraced ring meshes as its square), the chart lane refuses `TrimLoopOrientation`. No valid face has such a ring. Filed with the lanes' other differences on invalid loops, among them the clockwise island in a clockwise ring that still refuses under words naming δ: `work/tesslane/a-ring-nested-in-a-ring-refuses-under-the-chord-words.md` (P4).
- **A planar face thinner than its coordinates' own spacing can still be wound by rounding**, before any sign is read: the projection onto the chart rounds its polygon to no area (the face then refuses `BoundaryBoundsNoRegion`) or to the other winding (one triangle comes back flipped). The reviewer measured it on bare charts from a reach of about ε·2⁵² (1e8 at ε 1e-9); main did the same before this PR. No body witnesses it. Filed: `work/tesslane/a-planar-face-thinner-than-its-coordinates-spacing-is-wound-by-rounding.md` (P3).
- **No body through the public doors witnesses the chart lane's half.** Main deleted the one body-level row (the retraced-ring face) with its file while this PR was open; a chart-level row replaces it (`trimmed::tests::a_retraced_ring_inside_a_square_refuses_for_its_orientation`).
- **Float area signs in other crates** are on their owners' slates: `quad`'s trimmed quadrature and `step-import`'s chart (PR 9295), and `demos/tour`'s `uvdump` (`work/tesslane/uvdump-checks-a-loops-winding-by-a-float-shoelace-about-the-chart-origin.md`, P4).
- Three duplications the last review named are recorded in the log and not filed (a second exponent scaling beside `step-import`'s, a big-integer decoder in the rows that is kept so the oracle shares nothing with the read, a retraced-walk helper written three times in tests), with one class that is `geom-core`'s: an `Expansion` that overflows hangs instead of failing.

## Tests

- `geom-brep` `polygon_orientation` (15 rows). A tiny loop far from the origin reads its sign; 380 retraced loops read none; a near-slit one ulp either side reads its sign. A row checks every family against a sign computed in big integers from the floats' bits (sizes 31 to 65, collinear points an ulp off a line, retraced arcs, tiny circles far out, mixed magnitudes, subnormals, the span's edge), every polygon also reversed, with 2000 seeded scattered polygons added. Two written-out polygons pin the loss threshold from both sides, one pins the exact span from its unsafe side, and one walks 2²² sides at the largest float to pin the overflow bound (slow set, with a timeout so that an overflow is a red and not a hang).
- **Each constant has a mutation that reds a row**, run by the reviewer on the last head: the threshold made far too small or far too large, the span one binade too wide, the scale raised to where the sum overflows. Before the last fix pass three of the four survived every row.
- `planar::fill_rows`: a retraced ring meshes as its square; the area-17 ring refuses as orientation; the island in a ring refuses as chords; the notch and slit rows still mesh.
- `a_ring_outside_its_face_refuses::small_holes_far_from_the_planar_charts_origin_mesh`: four of the 58 plates through the public doors, at the default ε and at 1e-12. At ε 1e-6 it stands down with a printed line: the smallest hole that validates there is above the band the float sum misreads, so there is no witness to build (the reviewer swept 1488 valid plates at that ε with the old sum mutated in: none misread).

## Runs

- **Hosted CI on `f4a4370abf0`** (the last head that changes code; the commits after it change comments and `work/` only and bring main in): every job green but `test (kernel)`, which is red on one test at ε 1e-12 only, `sweep` `the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`. Of 14,950 tests at each of the three ε, that is the one failure. It is red on main and is on GREEN's slate (`work/green/main-red-a-thin-lemons-lune-refuses-at-1e-12-after-poly-torus.md`); this PR does not touch `sweep`'s source. So `gate ok` is red and the PR merged on the orchestrator's read.
- **The implementer, on that head:** `cargo nextest run --profile ci -p mesh -p geom-brep` 3412 of 3412; the touched rows at ε 1e-6 and 1e-12; clippy, fmt and the gates clean.
- **The reviewer, on that head:** the same set, 3411 of 3412. The one failure is a fuzz row of main's in `geom-brep` `curve_face::conic_quadric` that drew a bad seed (a known open row of GERM's; the seed is added to it). The PR touches nothing there.
- **Hosted slow probe** on the second head (run 48005356730, every row of `mesh` and `sweep`, slow sets included): 27 failures, all in `sweep`, the same 27 names as main's baseline run; none in `mesh`. Not re-run after the merge with main.

## Review

Single review, FULL, four passes (the tier and its reason are in the row).

- **First, on `ec75117cf4a`: not mergeable, one MAJOR, demonstrated.** The first-point anchor loses the exact zero of a retraced ring (above). The reviewer found no valid face that refuses (3462 tessellations).
- **Delta, on `85fad62c410`: approve with fixes.** The exact read held against a rational oracle (3922 polygons); its one finding of weight was that the read had an unchecked precondition whose failure was a wrong `None`. Taken as "answer every input".
- **Third pass, on `e2cb8fa6a6` (the merge with main, by a second reviewer): approve with fixes, no MAJOR.** The read held on 635,000 polygons against a big-integer sign. Two rows were owed, because the loss threshold and the span's unsafe side could be changed with every row green; both were added.
- **Delta confirm, on `f4a4370abf0`: approve with fixes**, the fixes being three sentences (a comment that overstated a measurement, two test docs), made in the commit after it.

What was not taken from each pass is in `work/tesslane/log.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
