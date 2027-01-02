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
closed: 2026-12-30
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

## Closed (2026-12-30)

PR 12103 fixed it, for a loft cut twice. A judgement now hands on each pair of
faces that it showed apart on one carrier (`BooleanBody::parted`), and the
fold's steps are given the fact (`nary::given_pairs`). The cause is the one
read above.

A merged face is told that it stands apart from a face only where every member
face in it does, so nothing read is acted on over a face that it does not
cover.

PR 11536 pins this row's own poses, and four more, in
`crates/sweep/tests/a_fold_knows_two_untouching_faces_are_on_one_carrier.rs`.
