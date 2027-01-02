---
id: a-fold-loses-that-an-untouched-pair-is-on-one-carrier-so-a-third-body-refuses-an-ordinary-union
kind: issue
title: A peg in a bore with interleaved seams unites as a pair, and refuses in every member order once any third body joins
status: closed
opened: 2026-12-24
priority: P1
refs: [10725]
cost: M
branch: splitdoor/fold-one-carrier
closed: 2026-12-26
---

Found by the review of PR 10725, and run again by that PR's lane on its head.
The review measured it on `main` too, so it is older than that PR.

**Pose.** The collar and the peg of `crates/sweep/tests/mate2_common`
(`collar()`, `peg_at(deg, 0.5, 2.0)`): a peg in a bore of its own radius, each
wall three 120° faces, the peg's seams turned from the bore's by `deg`. The
third body is a unit cube that touches neither, 3 or 50 away. ε 1e-9.

| `deg` | `union(collar, peg)` | `nary_boolean` union of the three, each of the six orders |
|---|---|---|
| 0 | builds | builds |
| 20 | builds | refuses `CurvedPierceUnsupported` |
| 60 | builds | refuses `CurvedPierceUnsupported`, or `CurvedPairUnsupported` at the interior-loop guard where the peg is listed before the collar |

The refusal is of the step that joins the two, wherever the cube stands. So
two parts that fit stop fitting once the document holds any third body.

**Cause, by reading.** Each bore face misses one of the peg's faces, though
the two lie on one cylinder. The crossing layer reads an edge that such a
face shares with its neighbour as lying on the other's carrier, and for that
it needs to know that the pair is on one carrier. In the pair Boolean the
glue door says so. In a fold, a step decides no carrier pair, and is given
the judgement's verdicts (`boolean::nary`). Those are read off the rows that
the judgement kept (`boolean::GlueVerdict::of_rows`), and a pair whose faces
never meet has no row (`glue::touched`; since PR 10725, `Glued::Parted`). So
the fact is lost between the judgement and the step.

**A likely cure**: the judgement hands on its parted pairs too, as facts that
the step reads and does not act on.

**Done** when the three bodies unite in every order at 20° and 60°, to the
volume of the pair's union and the cube.

## Closed (2026-12-26)

The cause is as read above, and it was shown by a run. It is wider than the
parted pairs: a pair that the glue door does glue, and whose faces never meet,
loses its row to `glue::touched` and its verdict with it.

The judgement now hands on each pair that it decided on one carrier and that
never touches (`BooleanBody::one_carrier_untouched`). A step is told of those
pairs, and it **confirms each over its own two faces** before it holds the
pair as on one carrier (`glue::confirmed`). It adds none. So nothing that a
judgement read is acted on over a face that it did not read. The fold of a
cut's tool does the same.

Pinned by `crates/sweep/tests/a_fold_knows_two_untouching_faces_are_on_one_carrier.rs`
and by `boolean::glued_pair_rows::a_step_holds_a_told_pair_only_over_its_own_two_faces`.
