---
id: two-distances-each-within-the-band-let-a-pair-cross-by-twice-it
kind: issue
title: Where both faces stand off the separator, each concedes its own distance within ε, and the pair may cross by twice it
status: open
opened: 2026-12-24
priority: P2
---


## Finding

`crates/topo/README.md` ("A side is read at the order of contact") gives a pair of cells two allowances. The most by which the rest can win "is one distance, and is conceded within ε", and "the error of the shared vertex or edge itself is held within ε separately".

Most readings meet it, because one face lies on the separator and only the other stands off it. In these both faces stand off, each distance is decided within ε alone, and the two may fall at one point. So the two faces may cross by up to 2 ε and be certified. Read off the code of `crates/topo/src/injective.rs`, and not measured: no body is known to cross so.

| Reading | On | The two distances | At one point? |
|---|---|---|---|
| The tie's plane, the faces on its opposite sides (`tied_parted`, `tied_side`, `tied_curve`) | main and the gate | Each face's own tied edge off the plane, over its whole run in the cell | Yes, near the vertex, where the two edges have not yet parted |
| A collapsed side at order two (`parted_at_collapse_two`) | the gate alone | Each cell's depth past the plane. Its doc argues that they are never summed, since each cell is held to its own side; that does not bound how far the two overlap | Yes, where the two headings lean opposite ways off the plane. Where they are exactly one heading, one cell alone dips |
| A straight-angle or horn corner (`bends_onto_face`), then any separator | main and the gate | The strip of the face that the presentation drops, within the depth, and what the separator concedes | They can lie at one place. The strip is measured along the face and the other across the separator, so they do not add as lengths |

The rim's cylinder (`rim_cylinder_read`, PR 10468) had the same defect, fixed there.

**The tie's plane, off the plane, is fixed on main** (`sides_parted`): how far one tied side lies past the other off it, and the depth their slopes leave, are one distance decided within ε. No body changed. How far the two lie past each other along the parting is still read by nothing, and is the same defect of the shared vertex's error: `work/embedgate/each-face-of-a-pair-concedes-the-shared-cells-error-for-itself.md` holds it.

## Fix

Add the two distances and decide the sum within ε once, for the first two. Both are values already read, and the change only certifies less. For the collapsed side, prove the case of one heading if it is to be read apart.

For the third, the bound and a count are below. No fix is owed until a pair is found that needs the sum.

Each wants a row that refuses 0.6 ε of each distance together and parts either alone, and a count of the bodies newly refused at three ε.

## The strip a corner drops

**Where.** At a straight angle, and at a horn beside a shared edge (`bends_onto_face`). The strip lies along the read edge's line, run on past the vertex. It is as wide as the depth `d`, measured across that line along the face, and `d` is within ε. A horn of two curves (`HornRay::opens`) drops nothing, since its quadrant holds both legs.

**How far it carries a point across the separator: at most `σ·d`**, where `σ` is the sine at which the face leaves the separator across that line. A dropped point is within `d` of a point on the line, and gains no more than that. So it reaches `d` only where the face stands square to the separator.

**When it would exceed one ε:** two faces that each drop a strip, `σₓdₓ + σ_yd_y`; or a strip beside another depth the same pair concedes, as at order two or under a tie's plane.

**What is known of the first.** A run past the shared cell is read only against a partner whose zero lies on that cell (`past_read`), so under a plane or a graph two strips do not meet. Two corners in one plane that share an edge and dip toward each other are not certified (`two_corners_that_dip_past_their_shared_line_are_not_parted`). That covers pairs that share an edge, and not every reading.

**Counted** on the gate at 71ef6e7f8d (2026-12-24): each strip's depth, the partner's strip, and the largest other depth read while the pair was, `σ` taken as 1, over every pair certified.

| ε | Fast sets of topo and sweep | Tests with a pair that has two such distances | Largest sum |
|---|---|---|---|
| 1e-9 | 9,187 | 2 | 8e-21 ε |
| 1e-6 | 9,187 | 3 | 8e-24 ε |
| 1e-12 | 9,187 | 3 | 8e-18 ε |

They are `cut_corner_rows::rims_running_on_through_a_vertex_shared_alone_are_parted`, a row; `band_turn_overrun_fillet::a_concave_overrun_fills_at_the_oracles_volume`; and, at the other two ε, `band_turn_overrun_fillet_model::a_brick_across_the_fillet_cylinder_by_its_ruling_crosses_and_one_past_its_trim_is_clear`. Of 1,273 slow tests picked by name, none has two. So on these bodies every strip is a rounding.

- 2026-12-24 — P2, from P1: by count nothing comes near ε. The tie's plane and the collapsed side have their fixes (PRs 10578 and 10599), and by argument only a strip beside another kind of depth is still open.
