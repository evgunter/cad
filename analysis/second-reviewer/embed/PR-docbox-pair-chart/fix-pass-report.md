EMBED PR 9639 fix pass: done. Head embed/docbox-pair-chart @ 3ac85552b0 (origin/main merged at 53a75b9177), pushed. Nothing running.

Each item → what I did:

1. door_bracket across a moved bracket.
- sym/read.rs `bracket`: `if sess.reads.moved || !opens(..) { return None }`, settled's rule; doc updated.
- Pin: geom-core `sym::read::tests::a_moving_values_bracket_is_read_through_the_door_and_not_across_a_moved_bracket`.
  - Over one bracket, y = x − x/2 over [0, 1] reads within [0, ½].
  - Moved [0,1]→[−1,½] and [−1,½]→[0,1] both read None.
  - Red without the guard (checked).

2. pair_vertices removed: the field, its Default, posed_boundary's line, the 116 literal lines, and the row assertion that read it.
- Confirmed the reviewers: the boundary_of block that would have written it was not in the branch.
- The docbox row has a dated "Correction to the slab's half, built" section.

3. One meet: `injective::plane_point(frame, p, pair)`, the single chart-map spelling. It meets through `geom_core::Real::meet_readings`: loud on a disjoint meet, the weaker decoration kept, an uncertified reading poisons.
- `met` and the two local chart closures are gone.

4. Pins. Mutants, each by the rows it reds (the topo pair-chart rows + the new presentation row):
- ALONE (pair reading without the meet): `injective::presentation_rows::a_moving_line_ends_cell_is_read_by_the_meet_and_never_past_the_members` (new, through the real present_plane).
- VALUE (lifted alone, the base reading): that row + pair_chart_rows' `a_cell_between_a_moving_ends_members…` + `a_moving_plane_edges…hold_every_member…`.
- HALF (pair shrunk to half, at the source and inside the read): `a_moving_plane_edges…hold_every_member…`.
- SWAP (u↔v): `a_cell_between…` + `a_moving_plane_edges…`. Two rows now, because the disjoint meet is loud.
- ORIGIN dropped: `a_cell_between…` + `a_moving_plane_edges…`.
- MOTION (clear removed, item 9): `a_window_read_through_a_motion_holds_no_pair_reading` (new).
- HONEST GAP on 4(b): the present_plane must-refuse cell (x ∈ [3.92, 3.94], past the end at the members whose end is 3.9) holds, but it does NOT separate the HALF mutant. `along` re-reads the moving end in x and len (the P2 row), so it can't place a cell within ~3× the end's width either way, and a half-width shrink stays inside that slack. HALF is caught only by the hold-members row. I said so in the P2 row.

5. door_bracket is required (no default), plus `const DOOR: bool` (item 8's skip). Arms: f64, Interval and Probe → None/false; Sym → the door/true. The trait is sealed in geom-core.
- Row filed: work/readreach/door-bracket-and-bracket-read-are-two-reads-of-one-boxed-value.md (P2). It cites both PRs, E12's "any bracket taken of the value", and BOXFINISH's lift row.

6. One spelling: the convex arm's points go through `plane_point` (no pair reading).
- Deviation, with the reason: it reads the boundary's vertex points, not plane_chart's carrier ends. A vertex and its edge's end agree only to tolerance, so switching inputs changes what that arm reads at f64, unmeasured.
- Row filed: work/embed/chord-on-place-and-the-harmonic-plane-map-chart-plane-points-off-the-one-spelling.md (P3).

7. The P2 along row: dated "The reason, restated". Scope, not bit-identity; tighter f64 enclosures are acceptable. It also records the pin limit above.

8. pair_chart returns early unless `T::DOOR`: no evals or dots at f64 or Interval.

9. Under a motion: NOT reachable today.
- The certificate (present_plane) runs only for one body, and `Sweep::run` debug-asserts "two sides of one body are read through no motion" (clearance.rs).
- Cleared anyway: window_of drops every rim's pair_chart when `placed.is_some()`, as posed_boundary does. Pinned by the MOTION row via a cfg(test) door `window_rims_for_rows`.

10. Style.
- `Rim::bare()` (cfg(test)) is the rows' one spelling of the defaults: 111 literals end `..Rim::bare()`, 6 that already had a base keep it, and posed_boundary spells pair_chart with its reason.
- pair_chart's bounds marker has its own reason: E12's read door, Ev's PR 8421 ruling, decides nothing.
- boundary_for_rows was already #[cfg(test)]; the new window_rims_for_rows is too.

11. For the PR body: the cure is narrow. The slab's moving ends certify. A moving V notch and the reviewer's notch plates still refuse on the budget: the moving-corner fork with designers. My round-hole trace now says that fork's stopping read is the order-zero corner offset, a joint read.

VERIFICATION (local, debug):
- Fast sets (ci): geom-core 1,465/1,465, topo 5,426/5,426, sweep 3,055/3,055 (with RUST_MIN_STACK).
- Diff rows incl. slow: sweep `a_slab_over_a_box_is_embedded` 1.00 s; topo pair_chart_rows 0.06–0.32 s; the new presentation row 0.01 s. The geom-core pin is in the fast set.
- Watch `a_moving_plane_edges…hold_every_member…`: 0.32 s at debug, near the 0.25 s bar. At the gate's opt-level 1 it should be under; if the gate flags it, it goes to the slow set.
- clippy -D warnings (geom-core, topo, all targets), fmt, scripts/run-gates.sh and work.py lint: clean.
- Last time's tilted_cap base reds are green on this merge.

Head: 3ac85552b0.
