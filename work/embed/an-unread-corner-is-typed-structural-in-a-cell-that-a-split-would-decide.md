---
id: an-unread-corner-is-typed-structural-in-a-cell-that-a-split-would-decide
kind: issue
title: An unread corner is typed Structural in a cell that a split would decide: a pair both of whose parts are stuck is refused before the walk splits
status: review
opened: 2026-12-01
priority: P0
cost: M
branch: embed/stuck-typing
pr: 7974
---



## Finding

From `embed/cone-image` (2026-12-01), measured on the landing branch at
`66370b338c` with that unit merged (`b9149e217`), read-only: a scratch
switch, no production change.

**The site.** `departure` in `crates/topo/src/injective.rs` (line 8426
at `b9149e217`):

```rust
if stuck(x, &px) && stuck(y, &py) {
    return Outcome::Refuse(EngineRefusal::Uncertified { .. arm: Departure });
}
```

`stuck` holds a part that is `Unpresented::Structural` (or a curve read
past the shared cell through a vertex in reach). `Structural` is to
mean that no smaller cell changes the answer. Where it is typed in a
cell that holds a corner no reading presents (`beside_curve`'s unread
corner, a plane's spike), that is true of the corner's own cell and
false of the pair: a split leaves the OTHER face in a smaller cell,
where it may be presented, and the first face's carrier then signs it
(separator 1), which reads nothing of the first face's presentation.

**First evidence: the trace.** A cone cut out through its base
(`BASE_CUT_UPRIGHT` in
`crates/sweep/tests/self_intersection_proves_injectivity.rs`), as
built, `f64`, the wall against the base piece, with the cone's line
corner switched off:

- one ask, at depth 0: the wall's cell `u[0, 2π] v[-1.414, 0]` is
  `Structural` (the rim vertex's corner has no reading), the base's
  whole cell is `Structural`, and the pair is refused at the site
  above. No split is made.

With the corner's reading present but its rectangle refused
(`leaves_line` answering `Structural` in the rim vertex's cell), the
wall answers `Local` at depth 0, the walk splits, the base is presented
in a quarter of its cell by its own corner (`zero Curve(XHi)`), and the
pair is certified by the wall's carrier over the base's presentation.
The body is `Embedded`. The same body, the same two faces, the same
wall cell typed `Structural`: what differs is whether the base had been
split when the wall's cell was typed.

**The switch.** With the return replaced by `return split` (a
both-stuck pair splits like any other; nothing else changed):

| | without the cone's line corner | with it |
|---|---|---|
| the 32 base-cut bodies (4 cuts × 4 poses × 2 scalars) | 32 `Embedded` (0 without the switch) | 32 (32) |
| the cap cut, the wrapped cut, the cut beside the wrap, the pencil (38 bodies) | all still `Uncertified { Departure }` | the same |
| splits over those 86 bodies | 83,764 (5,737) | 82,994 (39,688) |

The cap cut's two-arc vertex does NOT hold under the switch: it is
refused after 955 splits where it was refused after 3.

**The cone census through the verdict door** (22 census tests, the same
1,243 cone-bearing solids in every pass, `f64`):

| | `Embedded` | `Uncertified` | `Budget` | `Crosses` | splits | wall |
|---|---|---|---|---|---|---|
| no line corner, the return in | 978 | 254 | 9 | 2 | 971,842 | 392 s |
| line corner, the return in | 1,026 | 208 | 7 | 2 | 975,169 | 395 s |
| no line corner, the switch | 1,024 | 187 | 30 | 2 | 2,708,818 | 639 s |
| line corner, the switch | 1,026 | 187 | 28 | 2 | 2,677,284 | 663 s |

Solid by solid, under the switch alone: 46 refusals become `Embedded`
(the same 46 the cone's line corner turns); 21 move from `Uncertified`
at once to `Budget` after the walk runs out; none that was `Embedded`
or `Crosses` changes. Two more solids are `Embedded` only with the line
corner (they are `Budget` without it, switch or no).

**The negatives.** The suite at the default `ε` under the switch: 373
of 378. No row pinned `Crosses` or never-`Embedded` changes (the
pencil, the flaps, the footballs, the folds are green). The five red:

- three unit rows that pin this return by its answer and now read
  `Split`, none `Certified`
  (`presentation_rows::two_spikes_at_one_vertex_are_refused_without_a_split`,
  `two_faces_run_on_along_one_circle_from_both_sides_do_not_certify`,
  `two_arcs_of_one_circle_at_a_vertex_alone_are_read_on_through_it`);
- `a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam`
  still refuses `Departure`, on another pair than the row names;
- `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`: the
  `Interval` shell no longer refuses at `Departure` (what it answers
  was not read).

**The cost.** 2.8 times the splits and 1.6 times the wall time over the
census; the suite 74 s to 85 s. The worst solid is a needle cone's cut
(`a_plane_near_a_needle_cones_apex`), 65,531 splits to
`Budget { Pairs }`; the worst test goes from 21 s to 177 s
(`two_cones_through_one_apex_build_across_the_pose_families`). The 21
solids that now run to `Budget` are the price of not refusing early: a
pair that truly has no reading is found out by exhaustion.

## What this says of the tracker's unread-corner rows

A row whose body refuses `Departure` at depth 0 on a pair of two
`Structural` parts is this return, not yet a missing reading: the
reading is missing only if the body still refuses once the walk goes
on. The cone's line corner (`embed/cone-image`) is, for 46 of the 48
census solids it turns and for every `f64` leg of its body row, a way
of not being stuck; its rectangle bears a verdict only where the walk
is cut off before the other face's carrier is reached.

## What would close it

A decision on the return: split unless BOTH parts are stuck in cells
that cannot shrink away from one another (the two corners at one
vertex, which the three unit rows are about), with a bound on the cost
for a pair that has no reading at any depth. Not in `embed/cone-image`.

## Cut as a unit (2026-12-01, EMBED orchestrator)

Re-banded P0 and dispatched on `embed/stuck-typing`, design first. The
row is copied here from `embed/cone-image` (`039e755906`), where the
cone-image lane filed it with the measurement above, so the unit has a
row on main before that branch lands; the header differs from the
lane's copy (band, status, branch) and this section is added.

Why P0: the refusal lifts 46 of the 254 refused cone-bearing census
solids with no new reading, and under the switch the `Interval` shell
of the two-arc lune's hollow stops refusing
(`a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`), which
is the body of EMBEDCORNER's P0 `a-lunes-cavity-refuses-its-shell-at-interval`.
Every "unread corner" row on EMBEDCORNER and EMBEDCHART is to be
re-measured against this before a reading is built for it.

What the unit is NOT: removing the return. The switch costs 2.8 times
the splits on the census and sends 21 truly stuck solids to the pair
budget where they were refused at once; the cap cut's two-arc vertex
takes 955 splits to refuse where it took 3. The defect is the typing:
`Structural` is returned for a face in a cell where a smaller cell
holding the same corner IS presented (the base plane is `Structural`
whole and presented by its own corner one split later), so "both
stuck" is asserted of a pair that is not. The unit makes the typing
true, so the return keeps refusing at once what is stuck and stops
refusing what a split decides.

## Spec

1. **Measure first** (the instrument is `origin/embed/both-stuck-probe`):
   over the suite, the cone census and the corpus census through the
   gate, every ask refused at the both-stuck return: which face was
   typed `Structural`, by which function, and whether that face is
   presented in any sub-cell that holds the same unread corner or
   vertex. The false ones and the true ones, counted by function.
2. **The rule.** For each function that returns `Unpresented::Structural`,
   state what makes it true (no smaller cell holding the cell's stuck
   feature is presented, and the other face's carrier cannot sign the
   pair without this face's presentation) and make the code return
   `Local` where that is not shown. `stuck` and the return stay.
3. **Cost.** The suite and both censuses within about a tenth of their
   splits and wall time today; the truly stuck bodies (the cap cut's
   two-arc vertex, the pencil, the 21 solids the switch sends to the
   budget) still refuse at once or nearly, each pinned.
4. **Rows.** A body row for each kind of false `Structural` found, red
   on the base, in the pose list at both scalars; the three unit rows
   that pin the return by its answer
   (`two_spikes_at_one_vertex_are_refused_without_a_split`,
   `two_faces_run_on_along_one_circle_from_both_sides_do_not_certify`,
   `two_arcs_of_one_circle_at_a_vertex_alone_are_read_on_through_it`)
   keep their answers or are restated with the reason; no row pinned
   `Crosses` or never-`Embedded` moves.
5. **A newly refused valid body stops the unit.** A body pinned
   refusing that now holds is traced to the reading that certifies it
   before it is re-pinned.


Seam note (STRUT U2, PR 7941, 2026-12-02): `a_two_arc_lunes_hollow_is_refused_by_its_shell_at_interval`, cited twice above, is deleted. Check 12 refuses the seamed lune at rest, so `shell` no longer takes it. The live row is `self_intersection_proves_injectivity::the_revolve_built_lune_hollows_at_interval`: the lune as the revolve now builds it (one sphere face, no seam) hollows at `Interval`. EMBEDCORNER's P0 is noted the same way.
