# EMBEDCHART — review: extent-sliver

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8266, branch `embedchart/extent-sliver`.
- **Frozen head**: `e134af24897a8907beae9e0b6b97d003557a9d10` (main merged
  in; if the branch moved, review the head you fetched and say so).
- **Implementer brief**: `briefs/fix-extent-sliver.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`.
- **Design probes**: `origin/embedchart/design-sliver-A`,
  `origin/embedchart/design-sliver-B`; measure branch
  `origin/embedchart/extent-sliver-measure` (`TMP_EXTENT`; MEASUREMENT
  ONLY).
- **Probe branch**: `embedchart/extent-sliver-review-<your letter>`.

A face's extent (`clearance::extent_of` / `row_of` / `boundary_of`) is now
read at its corners:
- One `Row` type: ends in chain order, a monotone flag per axis, the axis
  it holds (`iso_of`), its chart box on non-monotone axes, and a `meets`
  flag for the joint into it.
- **The meet:** where one row holds axis k and the next moves
  monotonically on k, the moving row's end on k becomes the overlap of the
  two end enclosures. Disjoint → unchanged; both hold k → skipped. A joint
  is not met where its vertex is not certified apart from every singular
  point of the chart, or where it is the closing joint of a winding loop.
- **Hull per axis:** monotone axis by its (met) ends, else the box.
- No new concession; `chart_slack` unchanged; no `injective.rs`
  production change except `Boundary::extent`'s doc. The ulp boundary is
  pinned by `a_cell_touching_a_line_misses_the_copy_of_an_extent_ending_on_it`.

Moved and re-pinned: the torus/cylinder cut's two `Interval` legs →
`Embedded`; the rounded pocket's three → `Embedded` (GREEN's row noted);
`a_nodes_corners_hold` `∪` at `Interval` 7 of 8 legs → `Holds`; the
crossing rods' three off-grid `Interval` legs → `Embedded`;
`a_rod_less_a_tilted_slab` receipt `cornered` (13,16) → (13,18). Tour
identical (82/85); nothing from `Crosses` to `Embedded`; topo 4677/4677.
Mutants: no meet, meet on disjoint, ignore `meets`, every vertex off the
singular set, harmonic `Free` as monotone, copy one ulp low — each red.
One without a row: `meets` forced true inside `boundary_of`.

## Claims to falsify

1. **The meet is sound.** Two enclosures of one chart point intersect
   soundly — but only if both really enclose the *same* point. Find a
   joint where the two rows' ends are different chart points and the meet
   still fires: a pole or apex that the singular-set test misses (a
   sphere's pole reached off the octant, a cone's apex, a torus's inner
   equator if it is singular in the chart), a seam where one row is a
   period away but the enclosures still overlap, a closing joint of a
   loop that does not wind but crosses a seam, a joint at a vertex whose
   two pcurve ends disagree by more than their enclosures (edge
   certificate pinning). The forced-`meets` mutant has no row: build one.
2. **Monotone is monotone.** Iso lines/arcs, a harmonic `Angle` channel
   (`phase + winding·t`), a `Free` channel with `a = b = 0`. Check the
   classification reads the channel the row actually evaluates (not a
   neighbour's), on reversed half-edges, and on a periodic chart where
   the angle wraps (is the extreme then still at an end?).
3. **The hull never shrinks below the face.** A face with an inner loop
   or a row that is monotone on an axis but whose face bulges past it
   along another row; `face_extent`'s line check. Build a face whose true
   hull exceeds the new extent.
4. **The ulp boundary.** Is the pin on the right side of `chart_slack`
   vs the touch? Is the f64 copy vs interval line ulp gap at |hi| ≥ a
   turn covered?
5. **The moves are true.** Sample the moved bodies (pocket, torus cut,
   crossing rods) against an independent oracle. And **the tilted slab and
   crossing rods** (pins (13,16) and the off-grid `Interval` legs): PR
   8236 filed both as red on main
   (`work/green/main-red-the-tilted-slab-corner-count-and-the-crossing-rods-interval-pin.md`,
   on 8236's branch), failing identically with its pencil off on main
   `58029dc4b8`. This PR re-pins them as its own effect. Establish which is
   true: does main at the PR's merge base already read (13,18) / Embedded
   (so this PR merely absorbs main's red), or does main read (13,16) /
   refused and this PR moves them? Say how the two PRs should land
   (which re-pin wins; whether the GREEN row is moot).
6. **The sweep** (§5) and its blind spot: `boundary_of`'s `images` (reach
   and cover, P1 clip row), `posed_extent` (filed), other hulls from boxes.
7. **Couplings:** `Boundary::extent` feeds `face_extent` → `sheets` →
   `present_chart_in` / `unplaced_line` and `posed_extents_holding`.
   Any other reader of `row_of` or `Row`?

## Siblings and main

- Live on this track: PR 8236 (`embedchart/lens-pencil`, fix pass) and PR
  8275 (`embedchart/reflex-present`, fix pass). Test-merge and note
  conflicts; 8236's GREEN row overlaps this PR's re-pins (claim 5).
- Main's red, out of scope: `a_flush_union_at_the_session_boxs_wall_holds`
  at 1e-12 (GREEN's open row).
- `clearance.rs` is EMBEDWALK's; check the note in `work/embedwalk/log.md`.
