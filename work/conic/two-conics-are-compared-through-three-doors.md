---
id: two-conics-are-compared-through-three-doors
kind: issue
title: Two conics are compared through three doors of the conic: the same content, the same locus in either sense, and one's level along the other's position
status: closed
opened: 2026-11-23
priority: P1
cost: M
refs: [7523, 7510]
branch: conic/three-doors
closed: 2026-12-14
---

Owed by Ev's answer on PR 7523 (2026-11-23) and filed when CONIC opened. The three designers agree (their second round, and each final text in PR 7523's body) that code comparing two conics asks one of three questions, each a door of the conic and none a read of two centres:

- **the same content**: the two store the same curve (today `Curve3::same_content_by` walks the stored data, under PR 7510's gate);
- **the same locus, in either sense**: exactly, as an answer about the two curves and not about their frames;
- **one's level along the other's position**, read as a sign pattern: where the second runs inside, on and outside the first.

The readers that compare two conics today each form the comparison from both centres: in `curve_pair/pose.rs` `conic_conic` (whose parallel constant certified `Apart` for a circle crossing an arc-held ellipse), `coplanar_circles`, `coplanar_ellipses` and `one_curve_gap`; in topo `injective.rs` `one_conic` and `one_stated_conic`, and `ring_path.rs` `coplanar_apart`. `oneround/conic-pair-readers` re-poses the curve-pair ones as plain readings from the stored point; this row is the doors themselves and the callers that unit does not reach. Build on the polynomial along a conic (`the-certified-lanes-harmonics-of-a-conic-are-formed-about-its-centre`) where the level needs it.

## 2026-11-23: `one_stated_conic` reads no centre for two ellipses (`embed/conic-symmetry`)

Evidence for this row, from the EMBED lane. Since PR 7491
`one_stated_conic` compares two stored ellipses by `same_content` and
the stored `v`, never by a derived centre; `embed/conic-symmetry` widens
that to the other's exact restatements (`Ellipse::restatements`: the
seam a half turn on, run back, both), which is "the same locus, in
either sense: exactly" for the pairs an exact negation of stored numbers
reaches and for no other. Two circles are still compared by their whole
stored frames (`one_stated_plane`), and `one_conic`'s lifted arm still
reads the lifted centres as one value. What that leaves this row on the
EMBED side: a quarter turn
(`a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart`),
read as two by both of the certificate's readings, and an ellipse held
at its centre against the same one held on its arc, which the stated
reading says are two and the lifts say are one exactly where every
lifted component is a point, the derived centre among them (corrected
on 24 Nov from "both read as two today", after the review of PR 7640
showed the second through `one_conic`).

**What `oneround/conic-pair-readers` (PR 7543) left on the centre (2026-11-23).** `curve_pair/pose.rs` `one_curve_gap` still compares the two conics by their centres. It reads them through the gated door (`Conic::center`, under an `#[expect(clippy::disallowed_methods)]` naming this row) and charges as before: the semi-axes' scale with the frames' gap, `15.1u·(m_e + m_f) + 5u·g ≤ 16u`, which holds a derived centre's rounding. It is this row's same-locus door to build. `coplanar_circles` reads two circles' stored centres, which is not the placement class.

**A second centre left on the gated door (2026-11-24, PR 7543's V pass).** `curve_pair/pose.rs` `level_on` reads `a`'s centre in `b`'s centre frame for the coplanar level's fourth-derivative bound, `x₀`. It goes through `Conic::center` of both conics under an `#[expect(clippy::disallowed_methods)]` naming this row, the derived centres' rounding charged (`rounding_charge` of the two larger semi-axes). It was formed as `gx·A²/2 + P″(0)·û_b`, the same quantity through an evaluated point and its second derivative, which the census could not see. It feeds a bound, not a verdict; `the_level_fourth_bound_holds_with_the_centres_far_apart` holds it.


**`level_on`'s centres gone (2026-12-13, `conic/level-jet`).** The fourth-derivative bound's `|x₀|` is now read as the lesser, over two pairs of `a`'s antipodal points (parameters 0 and π, π/2 and 3π/2), of the larger `|X|` in each pair. `x₀` lies between the two values of each pair. Each `X` is read by `b` from the point it stores (`level_at`'s gradient), charged with the point's `running_point` bound and a short chain at its offset from `b`'s stored point. No centre is read, and `pose.rs`'s pin falls from 6 to 4. `Level` is door (3)'s reading as it stands: `b`'s level along `a`'s position, read point by point from the stored points. `coplanar_ellipses` reads its sign pattern. The door has not moved into `geom`: the polynomial along a conic is where its degree-2 reading belongs.


## Closed (2026-12-14, PR 9157, `conic/three-doors`)

Doors one and two are built on the conic, for circles and ellipses
alike, and the callers that compared two conics by their centres or
frames read them:

- the same content: `same_content_by`;
- the same locus in either sense, exactly: `same_locus`, with
  `restates` as the narrower check over the four exact-negation
  restatements;
- the banded one-curve gap, `pairing_gap`. It is a number the conic
  states bare, and each reader charges and decides it.
- `Conic::plane()` gives a conic's plane at its stored point with its
  stored axis. It is a gated centre door, counted by the census.

Verdicts moved in `topo::injective`'s `one_conic`, each against an exact
oracle in the PR.

Door three, one's level along the other, is not built in `geom`. Its
readers that remain (`pose.rs` `coplanar_circles` and `level_on`'s
`x₀`, `ring_path.rs` `coplanar_apart`) go to the P2 row
`the-level-of-one-conic-along-another-is-a-second-degree-two-reading-beside-conicpoly`.
No wrong verdict follows from them: `level_on` reads no centre since
`conic/level-jet`. The two opaque statements of one conic (`Statement`
beside `Position`, with `pairing_gap` a comparison the three-doors text
does not list, and the opaque plane `plane()` stands in for) go to
`a-conics-statement-and-its-position-are-two-opaque-readings-of-one-stored-conic`.

