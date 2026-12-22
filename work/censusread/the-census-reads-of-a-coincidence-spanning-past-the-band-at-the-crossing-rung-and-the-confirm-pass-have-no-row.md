---
id: the-census-reads-of-a-coincidence-spanning-past-the-band-at-the-crossing-rung-and-the-confirm-pass-have-no-row
kind: issue
title: The census's two reads of a Door 1 coincidence spanning past the band, at the crossing rung and the face-pair confirm pass, have no row
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band, 9731]
---


Found by PR 9731's delta read (BOXFINISH, MINOR-A, demonstrated).

**What is there.** PR 9731 gave two census readers of Door 1's
`CarrierEqError::Undecided` an arm for a coincidence whose reading
spans past the band's edge (`geom_core::Indeterminate::edge_reach`,
not `inside`), as over a parameter box wider than the band:

- `one_carrier` (`crates/topo/src/census.rs`) reads such a pair as
  `OneCarrier::Unread(Some(diag))`. Without the arm, the crossing rung
  (`ee_cross_backed`, the edge-edge crossing between two faces of a
  declared pair) read it as one carrier and gave a `SameSide` or
  `Unanswered` refusal where the escalation is the finding.
- `confirm_face_pair` pushes `CensusEscalated { cause: diag }` for such
  a pair. Without the arm, it was read as a patch and refused "in band"
  by the patch door.

Both arms only route a refusal that stays loud either way to the
cause that is true. Reverting both reds none of the 28 census
`same_side_*` and `opposed_box_*` rows.

**What closes it.** A row reaching each arm, red with the arm reverted:

- the crossing rung: two faces of a declared pair on near one carrier,
  at `Sym<Interval>` over a box wider than the band, with an edge of
  each crossing the other's, so the rung reads the pair's side;
- the confirm pass: a face-face contact record of two curved faces
  (cylinders) whose coincidence Door 1 reads over such a box.

Each asserts the escalation (`CensusEscalated` naming the coincidence's
diag) rather than the side-or-patch refusal.
