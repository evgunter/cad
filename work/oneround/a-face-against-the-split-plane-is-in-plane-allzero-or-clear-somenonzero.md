---
id: a-face-against-the-split-plane-is-in-plane-allzero-or-clear-somenonzero
kind: unit
title: A face against the split plane is in-plane by an AllZero or clear by a SomeNonzero
status: closed
opened: 2026-12-18
priority: P1
cost: M
parent: a-definite-sign-over-a-face-is-levered-past-its-displacement-arm
branch: oneround/split-plane-claims
pr: 9598
closed: 2026-12-19
---


Cut by the definite-sign re-scoping of 2026-12-18 (`oneround/dsu-rescope` @ `9eaf9633ce`, `scoping/definite-sign-2026-12-18.md` §3.2), the old U2's first half. Against `oneround/ev-definite-sign` (PR 7948's text).

**What is built.**
- `topo::splitting::parallel_face`: `FaceReach` drops `below` (no lever from
  below). For a **plane face**, `face_alignment` reads the All door over the
  face's region against the split plane: `AllZero` is in-plane
  (`ParallelFace` holds it; its doc stops saying "over the whole face" of
  anything else). For **any face**, the oblique arm is the Some door at a
  known point of the face's region: `SomeNonzero`. Neither → in band,
  refused under `COPLANAR`. The face's region comes from
  `topo::face_reach::face_region` (§3.1).
- `splitting::rules::apply_rule_a`: `WallReading::Clear` holds the
  `SomeNonzero`. `apply_rule_b`'s use of `Clear` reads the side it holds,
  at its point; where rule (b) needs a side the claim does not give,
  it refuses rather than guessing (the parallel-face row's "rule (b)
  needs the every-point claim, or a some-point claim at the point whose
  side it uses").
- `splitting::join::line_pairs`: the face's line is read from the same
  claims (`AllZero` keeps the book's rule; `SomeNonzero` pairs along the
  line; neither escalates `split_join_face_line`). `crossing_reach` goes if
  nothing else reads it.
- The curved wall's `Parallel` arm (tangent plane at the vertex, the
  osculation, `bends_into_material`, `Graze::Wall`) and `apex_reading` are
  left as they are; a curved wall's value cannot reach
  `goes_with_its_material` by type (the parallel-face row's two types,
  the curved one a placeholder named for what it reads).

**What it must show.**
- Claim to falsify: **in-plane only where every point of the face is
  within the band of the plane, clear only where a known point is past
  it.** Per-decision tallies, base against head, at ε 1e-9, 1e-12 and 1e-6
  on `topo`, `sweep`, `step-import`, `editor-core`, with the committed meter.
- Turns: `a_strip_within_the_band_of_the_plane_over_its_whole_top_refuses_the_split`
  (slab 100×1 hinged on its long side, k = ±0.05 and ±0.5: answers, in
  plane).
- **May newly refuse** (report to Ev): a plane face within Kε of the split
  plane everywhere but not within ε, long along the hinge: the same slab at
  k = 5 reads Oblique at its reach today and is in band after. Also a small
  curved face whose tangent plane is oblique but none of whose vertices or
  edge points stands past the band. Outcomes at each ε owed.
- Mutants, each red: Oblique from the boundary reach restored; `AllZero`
  from the vertices alone on a plane face with an arc edge bulging off the
  plane (the range must hold the edge's cover); `line_pairs` Positive from
  the spread restored; rule (b) taking a side from a claim that holds none.
  Compile-fail: a curved wall's value handed to `goes_with_its_material`.

**Not this unit.** U2b (the curved wall's contact at a vertex: the
osculation's `Margin::sagitta`, which bounds the sagitta from below, rule
(a)'s `Graze::Wall`, `apex_reading`'s `RulingGraze` holding its reach, and
`sweep/tests/a_long_cylinder_grazed_about_its_seam_refuses_the_side_it_is_not_shown_clear_on.rs`'s (renamed by PR 9598, which re-pins them as a typed refusal)
eight poses); `join::ruling_pairs` (PR 9031 edits it).


**Tier:** single FULL review on Fable (M: one consumer family on the doors already built, but it moves split decisions).

## Closed

Landed in `oneround/ev-definite-sign` by PR 9598 (merged 2026-12-19 as `9abdc7aab4`), after a single FULL review (APPROVE-WITH-FIXES, one MAJOR test gap), one fix pass, a delta read (APPROVE) and a prose push for its four NOTEs. Filed from it: `a-points-stand-off-read-by-the-vertex-classifier-and-by-the-plane-range-disagree-at-the-band-edge`.
