---
id: a-straight-corner-bending-off-its-lines-face-side-is-read-by-nothing-where-the-line-is-unshared
kind: issue
title: A plane's straight corner whose arc bends off the line's face side is read by nothing where the pair does not share the line (a vertex shared alone, or nothing shared)
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


## Finding

Left by the unit `a-plane-corner-is-read-whatever-the-pair-shares` (PR 9076, fix pass of 2026-12-13). The unit's step 1 reads: "Choose the edge to read from geometrically: the one the other bends onto, decided at its order of contact." The PR builds that step for one direction only.

**The corner.** A plane face's line edge runs on, tangent, into an arc at a vertex `V`. The arc bends **off** the line's face side; the face lies outside the arc's circle. Then the line, continued past `V`, lies on the arc's face side, so step 1 reads the corner from the arc.

**What the code does.** `injective::corner_of` puts the straight wall first wherever the pair shares neither wall (`OnShared::Alone`, `OnShared::Nothing`). The plane's line reading then refuses: `present_plane_corner` → `leaves_line`, the bend at order two decided away. `after_quadrant` keeps the quadrant's `Local` at a vertex alone. With nothing shared it leaves the cell to the readings after it, which also give `Local`. So the cell is read by nothing at any depth, and the walk halves on it to the floor. This is pinned in `injective::presentation_rows::a_straight_corner_is_read_by_its_line_whatever_the_pair_shares` (the bend-away leg, `Local` at both shares).

**What already reads it, where the arc is shared.** `present_curved` reads the arc alone through the corner, with the line decided onto its face side at order two (`leaving`). Its zero is the arc's curve (`Zero::Curve`): `a_line_tangent_to_the_arc_is_one_run_with_it_where_the_arc_bends_off_its_side`, the arc-shared leg.

**Why it is not built here: a reading that does not exist yet.** Read from an unshared arc, the zero would be:
- **at a vertex shared alone:** the one point `V` on the curve. No zero names that. `Zero::Curve` claims the whole curve in `R` (`sign_on` holds the separator on it, `On::holds`). The only curve read through a vertex alone is a `past` run (`Reading::Conic`, `alone_run`). `past_read`'s argument for it rests on that run passing `V` once over a conic's span, not on the arc being the face's boundary. A curve-side analogue of `through_read` (a curve through a vertex alone) would need its own argument in `sign_on`;
- **with nothing shared:** none. But a chart presentation's curved cut is carried only by its `Zero::Curve` (`face_side_of` reads it, and refuses a corner's presentation). A zero-free curved region is therefore the whole rectangle, which parts nothing more than the cell.

**What the fork said.** Design report B (`embedcorner/design-line-arc-junction-reports`, `reports/B.md`, Option A) puts this corner under "Where neither edge bends onto the other's face side, or the bend is within the band, the two are read as one run through the vertex, as today." That holds only where the line is shared (`run_from_line`, whose zero is the run along the shared line, `graph_run`). At an unshared share there is no run reading either.

## What a fix needs

A design decision, then a unit, in one of two forms:
- a curved zero through a vertex shared alone (a `Zero::Curve` naming `V` only), with `sign_on`'s argument for it;
- the one-run reading at an unshared share, its zero the vertex.

Either way, `corner_of` would then read the wall the other bends onto, rather than the straight one, at `Alone` and `Nothing`. No measured ask is known to need it: the fix pass of PR 9076 breaks down that unit's refused line reads by cause.

## 2026-12-23: read at a vertex shared alone, by the pieces

At a vertex shared alone the corner is now read in two pieces, cut by a ray into the face (`present_cut_corner`, `cut_apart`), whichever way the arc bends, so a partner that leaves the vertex along no ray of the face is parted there. What is left: a partner tied to the rim's own ray, and the case with nothing shared.
