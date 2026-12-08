Round 4: the first four traces are measured, and one of them cuts against the value we agreed. Same text to both designers; neither of you sees the other's reply until both are in.

An implementer lane ran traces 1 to 4 on main (`eaeb695ce`), N edited locally. Its section of the row is below, whole, followed by the row it filed. I have read them, not re-run them. In short: (i) the walked cylinder folds past a quarter turn at N = 4 and the walk cannot lay such a triangle at N = 5, as you both read; (ii) the natural refusal at N = 4 on the bored ball is raised by `join::held` on the torus face, not by `walk_face`; (iii) the N = 5 refusal is not the bored ball and not the test switch: a torus less a box refuses naturally at δ 1 and 1e9, its chart-arm face running the fold cure to the end of its budget (31 rounds, 62 points), and takes no fold round at N = 6 or 8; (iv) a shallow frustum refuses on the walk at N = 8 (filed as a defect).

Answer under the same two headings (`## For Ev`, `## For the orchestrator`), 60 lines at most, by reading unless you say otherwise:

1. What moves you, and what does not. Does the agreed rule (a width holds N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure) stand as worded, given a chart-arm face that exhausts its cure at 5?
2. Is the torus refusal at N = 5 a width some lane should state (which lane, what width, stated how), or a defect of the cure (each round's point lands nearer the rim side and the fold stands again) that N = 8 would also reach on another shape or δ? What single measurement would decide between those?
3. The value you now expect, and your confidence.
4. The README clause: the sentence "One binds: a walked cylinder face's triangle lies within one piece, and is wound into the face at a corner a quarter turn round from the middle of a short opposite side (`[mesh.winding]`)." Rewrite the clause's sentences that the traces make wrong, as you would sign them. If the binding width cannot be named until question 2 is measured, say what the clause should say meanwhile.
5. Does anything in Ev's two questions change: (a) whether a coarse mesh owes a look, (b) the rule?

=== The lane's section of the row (traces 1 to 4) ===

## Traces (2026-12-08)

Every trace ran locally on main `eaeb695ce` with `sizing::PIECES_PER_TURN` edited in a detached worktree (never committed) and `eprintln!` at each `FoldedTriangle` raising site: `trimmed::walk_face`'s own return, `TrimmedFace::attempt` at the end of its fold budget, `trimmed::mid_cure` (the cure's debris renamed as the fold), and `join::held`; plus, per chart face, the fold rounds and points the cure spent (`Rounds`). Debug build, `cargo nextest run -p mesh`.

### 1. Where the natural refusals are raised

**N = 4, the bored ball at δ 3** (`--test all -E 'test(a_shell_thinner_than_delta_meshes_split_or_unsplit) | test(a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge)'`). Measured: both rows refuse face 3v1 from **`join::held`**, not `walk_face`. Face 3v1 is the ball's **torus** face (ring (2, 1.05), the bore of radius 1 walked as face 4v1), meshed by the chart arm with no fold round. The walked cylinder 4v1 laid four pieces a turn, each a full quarter turn (rim points at u = 0, π/2, π, 3π/2 on both rims), and none of its triangles folded. The join split five sides of the torus patch (the census, unforced), each at the foot of its straight midpoint on the torus's inner equator (v = π, `join::point_at`): three ruling sides (u fixed, v 2.83 → 3.45) and two diagonals a quarter turn wide in u. Two pieces fold, e.g. chart corners (π, 2.832), (3π/4, π), (π/2, π): against the body's outward normal their corners read −0.50, −0.50, +0.06, while their unsplit parents read +0.67 at every corner (computed from the trace's chart points, `numpy`). The reach in azimuth is a quarter turn: the piece spans u π/2 → π, the side the parent split. *Shows:* at N = 4 the binding site on this body is the join's split of a quarter-turn side on a torus, the case `join::point_at`'s doc says the lanes do not lay; the walked cylinder at a full quarter turn opposite a full quarter turn does not fold. *Does not show:* that `walk_face` cannot fold at N = 4 (its trigger is a short chord opposite a full piece, which this walk does not have; trace 2).

**N = 5, `join::tests::every_lane_reads_the_pieces_of_its_split` at δ 1e9** (`--lib -E 'test(every_lane_reads_the_pieces_of_its_split)'`). Measured: face 5v1 is **not the bored ball**. The bored ball, the rod sliver and the ball less a box all pass; the refusal is the fourth body, **a torus (R 1, r 0.25) less the box x ≥ 0.5**, its inner torus face (v from π/2 to 3π/2). Raised by **`mid_cure`**: the chart arm's fold cure spent 31 rounds and 62 points, and the 32nd attempt met `UnresolvedWinding` on the face, renamed `FoldedTriangle`. The first folded triangles have a side on the rim v = π/2 (the tube's top circle, radius 1) 80° wide in u (−2.443 → −3.840) and a third corner at u = −π, v = 2.618; corner dots +0.79 at the third corner, −0.14 at both rim corners. Each round's point lands nearer the rim side (v 1.920, then 1.5707963267949119, then …017: by the last rounds within 1e-14 of it) and the fold stands again beside it.

**That refusal is natural, not the switch's.** A local scratch test (not committed) meshing the same body with plain `crate::tessellate`, no `FORCED`: measured at N = 5, δ 1e9 and δ 1 refuse `FoldedTriangle` (face 5v1, 31 rounds, 62 points), δ 0.3 and 0.1 mesh. At N = 6 and N = 8 all four δ mesh and **neither torus face takes a single fold round**. *Shows:* the row's "the N = 5 refusal on the bored ball at δ 1e9 runs under the test-only switch … the natural refusals begin at 4" is wrong on both counts: the body is the torus less a box, and it refuses at N = 5 without the switch. A chart face reaches the end of its fold cure at 5 and takes no round at 6 or 8. *Does not show:* the width at which this torus arm's rim side stops curing (a triangle on a rim side of any width folds when its third corner is near enough the rim, computed: least corner dot −0.25 at 50.6°, −0.59 at 80°, so it is the lattice's placement at N = 5, not a width read off the side alone), nor which of the body's torus faces' sides `[mesh.sizing]` makes 80° wide at N = 5 and how wide at 6.

### 2. A forced walked cylinder

A scratch test in `crates/mesh/tests/split_rulings.rs` (worktree only, not committed): the tube made by revolving the rectangle x 0.5 → 1, y 0 → 1 about y (`turned`, `Revolution::Full`), its outer cylinder's rims split with `Body::split_edge` (a public door; no boolean was found that places rim vertices at chosen azimuths, so the construction is the split, not a natural body), meshed by `mesh::tessellate` at δ 1e9 and δ 1, `check_mesh` on success. Top rim split at a and a + 1° to 4° (a short chord), bottom rim at b just past it, so the walk's triangle on the short chord takes its third corner at the bottom rim's u = 0, a single piece b wide. Measured (`walk_face enter` printed each face's polygon to confirm the pieces):

| top splits | bottom split | reach from the short side's middle | N = 4 | N = 5 |
|---|---|---|---|---|
| 105°, 109° | 110° | 107° | `FoldedTriangle`, raised by `walk_face` | meshes, closed (the 110° arc is two pieces) |
| 90.5°, 91.5° | 92° | 91° | `FoldedTriangle`, `walk_face` | meshes, closed |
| 87.5°, 88.5° | 89° | 88° | meshes, closed | meshes, closed |
| 84°, 85.5° | 86° | 84.75° | meshes, closed | meshes, closed (86° is one piece under 86.4°) |

The same at both δ. The folded triangle at 107°: chart corners (1.902, 0), (1.833, 0), (0, −1). *Shows:* the designers' reading holds: a walked cylinder triangle folds once its third corner is past a quarter turn from the middle of the opposite short side, the walk reaches it at N = 4 (a piece up to 112.5°) and cannot at N = 5 (read from `ruled_walk::Rows::walk`, not run: the walk's third corner and the short side lie in one piece of the opposite rim, so the reach is under that piece's width, at most 86.4°). The falsifier did not fire. *Does not show:* that the walked cylinder is the binding width; trace 1's torus at N = 5 binds first.

### 3. `trimmed::walkable` and shallow frustums

Read: `walkable` admits any cylinder or cone face with no ring whose outer lift is straight rows in one or two rim runs. It reads no half-angle and no rim ratio, so shallow frustums are walked. Measured at **N = 8** on main (scratch test, not committed: a tube revolved from (0.5, 0), (r₁, 0), (1, h), (1, 0.5), (0.5, 0.5), meshed by `mesh::tessellate`):

- With `Body::split_edge` (h 0.02, r₁ 0.9; small rim split at 40° and 42°, large rim at 44°): `FoldedTriangle` raised by `walk_face`, δ 1e9 and 0.1.
- **With no split** (h 0.01, r₁ 0.95; a 40-point δ sweep from 1e-3 to 2): `FoldedTriangle` raised by `walk_face` at δ 0.0728, and at 0.075 when re-run. The large rim takes 9 chords of 40° and the small rim 8 of 45°. The folded triangle has its side on the large rim (200° → 240°) and its third corner on the small rim at 225°. Four other (h, r₁) shapes mesh at every δ.

This is not the brief's shape: the brief had a short chord on the small rim. Here the small rim's point lies past the large rim's chord in the development, which happens once r₁/r₂ > cos(w·sin α / 2) (computed: 37.1° for this cone). Filed as `a-shallow-frustum-walks-into-a-fold`; `a-ruling-split-a-hair-from-its-end-folds-a-triangle` (closed, the chart lane) and `a-needle-funnel-cut-at-its-apex-refuses-folded` (the chart lane at the apex) are not it. *Shows:* a walked face can fold with no cure at N = 8, at a width that goes to 0 as the frustum flattens: a defect, not a width that holds N up. *Does not show:* how often a smaller N reaches it (a wider piece meets the bound sooner, so it can only get more frequent).

### 4. What the fold cure costs

`cargo nextest run -p mesh --profile ci -E 'not test(/trace_/)'` (the fast set, 495 rows, debug) at N = 8, 6 and 5 on main. Each chart-arm face meshing appended its fold rounds, fold points, correction rounds and outcome to a file. A face meshed twice counts twice. Measured:

| N | rows red | chart-face meshings | with any fold round | rounds taken (count of meshings) | most rounds / points |
|---|---|---|---|---|---|
| 8 | 0 | 1008 | 12 | 1 (4), 2 (6), 5 (2) | 5 / 18 |
| 6 | 13 | 896 | 12 | the same | 5 / 18 |
| 5 | 14 | 892 | 13 | the same, and **31 (1)** | **31 / 62** |

The 12 at every N are 10 sphere faces and 2 cone faces (the most is `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`'s cone, 5 rounds). The one face new at N = 5 is trace 1's torus less a box (`join::tests::every_lane_reads_the_pieces_of_its_split`, face 5v1): 31 rounds and 62 points, then the cure's own debris, refused. The rows red at 6 and 5 are the count pins the row already lists, the volume row, and at 5 the join row. *Shows:* below 8 the cure's work does not grow (no face nearer the budget of 32 at 6 than at 8), until one face at N = 5 exhausts it. That face takes no round at 8 or 6. *Does not show:* the slow set or `sweep` (the hosted N = 5 `sweep` run is the orchestrator's), nor torus bodies the fast set does not build.

=== The row the lane filed ===

---
id: a-shallow-frustum-walks-into-a-fold
kind: issue
title: a shallow frustum whose rims take different chord counts refuses FoldedTriangle on the walk at N = 8
status: open
opened: 2026-12-08
priority: P2
cost: M
---


Found by the pieces-a-turn traces (`how-few-pieces-a-turn-the-angular-cap-can-allow`, "Traces", trace 3). A valid body refuses at today's N = 8, so it is a defect reachable now and not a width that holds N up.

## The body

The polygon (0.5, 0), (0.95, 0), (1, 0.01), (1, 0.5), (0.5, 0.5) revolved a full turn about `y` (`split_rulings::turned`, `Revolution::Full`): a tube whose outer wall steps out through a cone face of half-angle 78.7° (`atan(0.05 / 0.01)`) from a small rim of radius 0.95 at y = 0 to a large rim of radius 1 at y = 0.01. No split, no boolean.

## What it answers

Measured on main `eaeb695ce` (N = 8, default ε, debug, a scratch test not committed), `mesh::tessellate`:

- δ 0.0728 and δ 0.075: `FoldedTriangle` on the cone face (6v1), raised by `trimmed::walk_face` at its own return (no cure; instrumented, not read off the message).
- δ 0.065, 0.07, 0.08: meshes, closed. A 40-point sweep from δ 1e-3 to 2 refused at 0.0728 alone.
- The frusta (h, r1) = (0.02, 0.9), (0.05, 0.9), (0.1, 0.8), (0.02, 0.6) mesh at all 40 δ.

At δ 0.0728 the large rim is chorded in 9 pieces of 40° and the small rim in 8 of 45°. The folded triangle has its side on the large rim (u 200° → 240°) and its third corner on the small rim at u 225°.

## Why (read and computed, not run)

`trimmed::walkable` admits every cylinder or cone face of two rims and two rulings (or one rim and an apex): it reads no half-angle and no rim ratio. In the cone's development (radius = slant distance s, angle = u·sin α) the large rim's chord of chart width w passes the apex at s₂·cos(w·sin α / 2). A small-rim point lies beyond that chord, so its triangle is wound against the face, when s₁/s₂ = r₁/r₂ > cos(w·sin α / 2). Here r₁/r₂ = 0.95 and cos(40° · 0.981 / 2) = 0.942: any large-rim piece over 37.1° folds when the walk sets a small-rim point near its middle. `ruled_walk::Rows::walk` does that whenever the two rims' counts differ. On rims with matched points the third corner sits at a chord's end and never folds. The width this reads goes to 0 as r₁/r₂ → 1, so no N cures it: the fold rides on the two rims' chord counts disagreeing.

The trace also built a split-edge witness (`Body::split_edge` on both rims: small rim at 40° and 42°, large rim at 44°; h 0.02, r₁ 0.9) that refuses the same way at δ 1e9 and 0.1.

## Not measured

Whether the chart lane would mesh the face (forcing it off the walk is a source edit), and which hosted suite rows hold a frustum shallow enough to reach this.
