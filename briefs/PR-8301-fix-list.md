# PR 8301 — the review, adjudicated: your fix list (08:48Z 2026-12-05)

Verdict APPROVE-WITH-FIXES, no MAJOR. The reviewer ran about 2,300 lemon cells
(scales, two poses, δ 1e-6 to 1e9, three ε) with no panic; the fix is right on
every body it could build. Hosted CI on `5b65b270bed` is green, every job.
What follows is all of it; do it as one fix pass and ONE push.

## Code

1. **One home for "this loop is the wrap strip between two singular points".**
   `walk::wrap_strip` (walk.rs ~949) already decides it, to place the
   columns, and drops it; `tessellate_curved` re-derives it from the polygon
   (`e.pole && e.v == v` on both rows, and `cdt::ids_at_two_uvs`). The
   re-derivation rests on a float equality whose premise is stated only in
   `entries_off_bbox`'s doc: if it ever failed, the floor would switch off
   silently and the panic would return. Have the walk hand the lane what it
   decided, if that is a field on what the walk already returns. If it would
   widen an interface more than the fix is worth, keep the polygon reading,
   say in your report what it would have taken, and state the equality's
   premise where the equality is. Either way the two-edge meridian (item 4)
   must take the floor.
2. **The floor on the arms it cannot reach.** It is applied after the
   `match`, on every arm, beside two arms that `debug_assert!(!has_pole)`
   for exactly this kind of fact, and `grid_counts`' doc now says both that
   the ruled arms take no rows whatever the walk carries and that the flag
   floors the rows on every arm; `pole_columns`' doc ("`(nu, 1)` by
   construction") and the cone row's doc (~3084, "at any column count") cite
   the old premise. Make the code and the three docs say one thing: the arms
   that cannot carry two singular rows say so in the form that fails if it
   stops being true. (The reviewer's mutant "floor on the spindle arm only"
   survives everything; after this, say what holds the sphere arm's case or
   that it is unreachable there too, `nv ≥ 4`, and asserted or not.)
3. **The KNOWN SIBLING CLASS paragraph** on `grid_counts` is not true of the
   tree: it names the sphere and torus arms and `trimmed::lattice_candidates`,
   not the spindle arm, whose `nv = 1` members exist (the lune and the half
   lemon, no interior point); and it says the rest "stay certificate-
   backstopped (measured watertight and in-tolerance)", which the member this
   PR fixes was not. Rewrite it true, present tense, naming this member and
   what holds it.

## Rows (`crates/sweep/tests/the_football_revolves.rs`)

4. **The two-edge wrap meridian has no row.** The football drawn as two arcs
   meeting at its widest point revolves full to ONE spindle face; its loop has
   four traversals, gets no chord floor, and its junction vertex is the
   non-pole id at two UVs. It panicked without the floor (`R` −0.99999 at
   δ ≥ 1e-2, −0.999 at δ ≥ 0.1). Add the row beside the witness:
   `football_halves(-0.99999, 1.0)` and `(-9.9999, 10.0)` revolved full,
   assert one `Surface::Spindle` face, `tessellate` at δ 10h and 2h,
   `check_mesh` and `check_winding`; red with the census's stop when the
   floor goes (run that mutant).
5. **The witness's distance leg cannot go red.** Its smallest δ is 0.2h, at
   least 28 times the lemon's greatest radius w, and no point of a mesh with
   its vertices on a convex lemon is farther than w from it. My ruling said
   "δ on both sides of the band's width": the width that matters is w, not the
   half-length. Add cells with δ under w (w/2 and w/10, or what the doors
   admit) so the leg is live, and show it live: a mutant or a deliberately
   wrong reference that reds it. Say in the row's doc which legs can fail in
   which cells.
6. **"One row" is unpinned**: the floor at 3 passes everything. At a cell
   where the floor fires, pin what one row is (the reviewer measured
   `nu = 8`, 7 interior points, 16 triangles, the same at δ 1e9), as the
   sizing rule's no-margin (`crates/mesh/README.md` `[mesh.sizing]`, "No
   safety factor"). The floor-at-3 mutant then reds.
7. **The skip is over-wide.** `thin_lemon`'s revolve arm skips on ANY
   `RevolveError`, and no ε row has a revolve refusal on these four scales
   today, so a regression that refused two of four scales would pass at the
   default ε. Skip only the typed refusal that a named ε row needs, by its
   variant; everything else fails the row. "Skips loudly on stderr" is silent
   under a passing nextest run, so the row's doc says which scales each ε row
   reads (default, 1e-9, 1e-12: all four; 1e-6: (−9.9999, 10) and (−4.9999, 5)).
8. **`a_thin_lemons_lune_and_half_take_no_row`** stays: it is what holds the
   condition's two facts. Its doc says what it is: a floor applied where the
   boundary already gives triangles is margin the sizing rule forbids, not a
   wrong mesh (with a row forced on, the lune and the half lemon still mesh
   closed, wound and within δ); and that it reads the first scale its door
   admits.
9. **One home in the test file**: the `half` closure re-spells
   `(-big / r).acos()` beside the file's `apex_angle`, and `h` is written
   out four times there and once in `revolve_common`.

## Text

10. `work/tesslane/no-door-builds-a-trimmed-spindle-face.md`'s first bullet
    says a lemon builds "two spindle faces"; it is one. Fix it there.
11. On the unit's item, one dated line: the class is wider than "narrower than
    δ". Without the floor every lemon with (r+R)/r ≤ 1e-2 panicked at δ ≥ 2h,
    `R` −0.99 included (310 of the reviewer's 878 cells).
12. For the PR body (send me the changed sections, I patch it): the class as
    in 11; what the mesh is where the floor fires (an octagonal bipyramid, 16
    triangles, 0.563 of the lemon's volume, both distances under 0.05 δ: within
    δ and not the volume, which `tessellate` does not promise); the two-edge
    meridian and why the "fewest chords" argument is the one-edge loop's only;
    the hosted times of the two rows (0.016–0.023 s and 0.065–0.098 s; the
    0.17–0.26 s figure was local).

## Before the push

Merge `origin/main` first if it has moved under `crates/mesh` or the file.
`cargo fmt --check`; clippy on `mesh` and `sweep`; `scripts/run-gates.sh`;
`mesh`'s fast set and `d9_mesh_goldens`; `sweep --profile ci`; the football
file whole, and its rows at ε 1e-6, 1e-9, 1e-12; every mutant in this list and
your three, each red on its row and only there. PR 7615's head is still not
up; do not wait for it.

Report (at most 60 lines): head; per item, done or argued down with the
reason; mutants; what ran; what moved; the PR body sections. Then end your
turn.
