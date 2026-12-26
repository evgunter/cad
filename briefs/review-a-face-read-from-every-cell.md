# Review: PR 11369, a face is read at a point from every cell of it that holds the point

Tier: **single, full**. The census reads whether two faces share area at a touch. A wrong
"no area" lets an overlap through unnamed; a wrong "shares area" refuses a sound body.

- Branch `scalar/a-face-read-from-every-cell`; frozen head and base in your prompt. The body was
  written before main was merged in, and its "What did not run" is being run by the lane.
- Row: `work/scalar/a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it.md`. Brief:
  `finish-a-face-read-from-every-cell.md`.
- Code: `contain::cells_at`; `face_cone`, `cones_meet`, `materials_meet`, `planar_interiors_meet`,
  `tangent_sectors` in `crates/topo/src/census.rs`.

## Claims to falsify

1. **`planar_interiors_meet`'s `Ok(false)` is a certificate**: no pair of faces that shares area is answered so.
   Use an oracle of your own (exact rational or polygon clipping), over generated faces whose corners
   stand on their own other edges, whose edges touch, with two vertices at one place, struts, seams and holes.
2. **`Ok(true)` is right too.** Suspected on main and here: the Sides probe answers it of two edges that cross
   without asking the cones, so a face notched up to the crossing could read a wrong `true`. The lane is
   looking at it; reach a verdict of your own.
3. **`cells_at` names every cell there**, and one in band refuses, never drops. At `f64`, `Interval`, over a box.
4. **A crossing's word is taken only for the two edges that cross**, and every other edge there is asked.
5. **The seat now answers for touches at such points**: the row's triangle leaves 1 record where it left 7. What is
   lost with the other six? Does a later op, or a verdict of validation, read any of them?
6. **What main added since** (some twenty commits to `census.rs`: questions over a box, the glue's record for a cell,
   a bulged wall on a plane) has no reader that still takes a face's cone or cell from one cell. The
   lane found none by reading. Look by the data and not by callers' names.
7. **`tangent_sectors` keeps its own gathering for a true reason.** Two gatherings of one thing is Q1.
8. The cost: 0.1 s in 420 s by the body. Is it so for a face of some thousand edges?

Mutants of your own besides the six in the body. Also the style lane, PR body included.
