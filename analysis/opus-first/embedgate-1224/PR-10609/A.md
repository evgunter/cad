

**Verdict: APPROVE-WITH-FIXES.** I found no body with crossing faces or overlapping material that passes, and the reading beside the line held against a sampling oracle. The fixes are a guard that does not guard for two cylinders, refusal names that say the wrong thing, and paths with no row.

Head 8762ea843c. Scratch tests and env-switched mutants were built into topo's lib tests and sweep's `all`, then the tree was restored. Scratch files are in `r10609-*`.

## Findings

**MINOR 1. The outward-sign guard is void for two cylinders.** `injective.rs:25691`, doc at `:25716`. Sure, demonstrated.
- `touch_apart` ORs the two orders. A solid rod tangent from inside a larger solid rod (material overlapping) reads apart: `of big on rod` false, `of rod on big` true.
- A bore inside a bore's void reads apart the same way.
- The doc says "a cell bending to the other side is not cleared here", which holds only for a plane.
- `a_rod_tangent_from_inside_is_not_read_apart` (`touch_rows.rs:326`) flips only a plate.
- Not exploitable as far as I can see: tier 3′'s confirm reads the sides (`census.rs` `sides_defect`, `MaterialOnBothSides`) before the tie exists. That is by inspection; I built no such whole body. The sidedness rests on that confirm alone, and no row pins it for this pair.

**MINOR 2. Refusal names say the wrong thing.** `boolean/mod.rs:11212-11221`. Sure, by inspection.
- Any sphere is `FaceFacePoint`, before anything is read. The tracker row (`the-gate-has-no-tie-reading-…md:25`) says a ball seated in a cone along a circle refuses `FaceFaceCurvedLocus`. It doesn't.
- `Err(_)` from `tangent_pair_at_rest` (a margin in band, a line that cannot be read) is named `FaceFaceNotOneTouch`.
- `Ok(_)` sends `Apart` and `NotTangent` to `FaceFaceCurvedLocus`.
- The only `FaceFaceCurvedLocus` row (`census/ties.rs:1731`) is two parallel planes, which is neither a curve nor a line.

**MINOR 3. Paths with no row.** Sure.
- **An end at a vertex** (`ties.rs:449`, `sweep_self_touch_points`' `here`). A mutant dropping every vertex ray is green on all 55 topo touch rows and on the three sweep rows (run). Every row's ends are edge–edge meetings.
- **`FaceFacePoint`**: no test names it (grep).
- **`FaceFaceNotOneTouch`** for two stretches or a hole on the line: the only row is a stretch along a boundary.
- **`to_far` failing** (`ties.rs:1196`).
- The body's "each refuses by its own name" is unpinned for these.

**MINOR 4. "Never offered to the search" is guarded only by a slow row.** `clearance.rs:4110`. Sure, demonstrated.
- With the tied pair sent on to the ordinary path, all topo rows stay green.
- The joined body goes red only after 540 s, as `Budget { Pairs: 65536 }`.
- That row is outside the default filter (`.config/nextest.toml`).

**NOTE 5. An ordinary shared vertex counts as a named end.** `ties.rs:1148`, `:1233`. Likely, by inspection.
- `one_point` is true for `v == w`, so no tie is needed. The body and README say "another tie names".
- Such a vertex is no seed, so the link is never read there with the cut.
- I think this is sound, since `touch_clears` is about carriers. It is unstated and has no row.

**NOTE 6. `Along::Touch` carries no identity.** `link.rs:1186`, `:6144`; `second_order.rs:721`. Unsure, by inspection.
- Two touch lines ending at one point would let `Close::Open` and the `strange` exemption apply across pairs the record does not tie.
- Horns and apex lobes are not checked for holding the ray in `cut_at_touches`.
- I built no case of either.

**NOTE 7. The row's ratified-looking spec was replaced, undisclosed.** Sure. The tracker row's "Spec: the touch line" (two designers; slit rims, `carrier` in the tie, `FaceFaceOnTiedEdge`, eight pins including a notched plate, a sphere on a plate and a one-reader pin) is deleted. A different design landed. The body does not say so, or which pins were dropped.

**NOTE 8. The link trusts one stored surface entirely.** `link.rs:6185`. Sure, demonstrated. Hand-built, a foot 1 mm above or below the plate's underside on "one surface" rests. That is as documented, and it leans on tier 3 holding faces on their surface.

## What held (demonstrated)

- **`touch_clears` against an oracle.** 24,000 random cases: plane either way up, rod under, bore about, ball, crossed axes; random pose, 1 m and 700 m out; sink −1.5 to 3 ε (some ×30), lean to 3 ε/m, line jittered by ε, cells a turn on.
  - No cleared cell lies deeper than 0.999 ε behind the carrier.
  - The threshold is exactly ε: 0.99 clears, 1.01 refuses.
  - Soundness does not depend on `u0`, so the line's error adds nothing. One ε is conceded in all.
  - A plane cleared 100% of cells over the line no deeper than 0.9 ε, and rod-on-rod about 70%.
- **`part_across`**, by inspection. The dropped part is exact for a plane with any `n`. For a cylinder it is exact up to the axis's unit rounding, second order and negligible. `psi'` and `psi''` are enclosed over all heights, since the Hessian and gradient are invariant along the dropped part.
- **Whole bodies by honest Booleans.**
  - Built: sunk 0.4 and 0.9 ε, lifted 0.4 and 0.9 ε, tilted ±0.4 ε/m, a rod between two plates (two face–face records).
  - Refused by the Boolean before the gate: sunk 1.5 ε or more, tilted ±0.9 ε/m or more, every sink-plus-tilt combination.
  - The complement refuses `CuspEdgesMissing`.
  - Nothing past ε built.
- **Link by hand.**
  - The plate turned 1e-5 to 1e-2 rad about the line never rests.
  - The complement and an upside-down foot on the one surface refuse.
- **Mutants rerun, each red on a row:** sign, depth, plane keeps nothing, cylinder keeps nothing (one row only, the leaning rod), nothing dropped, cut at a held ray, two surfaces joined, strange sheet passed, open for any pair, open sliver passed.
- **Unchanged readings**, by inspection: with no touches every new branch is a no-op.

## Ratings

- **Idiom and structure: 3.** The reading is small and the argument is right. `faces[k]` rides beside the sectors by convention, and the touch map is carried through three structs.
- **Test quality: 3.** The reading's rows are sharp and mutants bite. The vertex-end path, three of four refusal names and the both-orders case have none. No must-refuse row for a sunk rod is on a finished body, which the body says.
- **Honesty of docs and comments: 3.** The body is candid about cell-only rows and unrun sets. The sign doc overstates, the tracker row contradicts the code on spheres, and the spec swap is silent.

## Style

- **Q1** (matters most). The pose "1.1 rad about (0.3, −0.5, 0.8)" is written three times (`injective/touch_rows.rs:50`, `link/touch_rows.rs:30`, `census/touch_line_rows.rs:72`). Every "turned" row is that one pose. Sure.
- **Q1.** `touch.at` is mapped in two copied loops (`rest_facts.rs:1192`, `:1226`). Sure.
- **Q2** (matters). The doc of `touch_clears` is longer than its code, and its last paragraph is the one MINOR 1 falsifies. Sure.
- **Q3.** `apart_over`'s "either way round" assertion can hardly fail: `touch_apart` is symmetric once both faces hold the line. Likely.
- **Q4.** `the-gate-has-no-tie-reading-for-two-edges-crossing…md:66` still says the touch line "has no tie reading at all". Sure.
- **Q5.** `UnreadTie::FaceFaceNotOneTouch` promises "one stretch", and returns for unreadable lines too. Sure.
- **Q6.** The flush end on two surfaces is disclosed and scheduled (P3 row). The line ending inside a face is "the next PR", with no row I found. Likely.
- **Q7.** `Along::Touch` should name its touch. Unsure.
- **Q7.** A tied pair refuses as `CertificateArm::SecondOrder` on `SharedCell::Face`, which borrows another arm's name. Unsure.

## Not checked

- Rows at 1e-6 and 1e-12, the 15 census tests, clippy, the gates, and topo's or sweep's fast sets.
- A finished body with stale geometry, sunk under a kept record. I found no honest way to build one.
- A nested-rod whole body, for MINOR 1's confirm.
- `touch_of` with two named points in band, or a hole on the line: inspection only.
- Cone, torus and spline carriers in the oracle. The gate derives no line for them.
- The link with a direction-sampling oracle of my own. I ran hand-built adversarial links instead.
- PR 10294's parts.
- The base's reds.
