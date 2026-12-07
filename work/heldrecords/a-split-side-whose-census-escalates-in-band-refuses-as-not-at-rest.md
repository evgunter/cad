---
id: a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest
kind: issue
title: A split side whose census escalates in band would refuse as the kernel's ResultNotAtRest, not as an escalation
status: closed
opened: 2026-10-28
priority: P1
cost: E
closed: 2026-12-07
---


Found by the tier-3′ gate measurement (`splitdoor/split-gate-3prime`, 2026-10-28), cause D. It is a blocker of `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime` before that gate flips.

With the split gated at tier 3′, a side whose census returns `CensusEscalated Indeterminate` refuses as `SplitFinishError::ResultNotAtRest`. These are the predicates `bool_contact_vertex` and `curve_pair_pose_extreme`/`offset`, with margins inside the band. An in-band reading is the user's lever, an escalation, not a kernel invariant. Map census escalations to the split's escalated refusal at the gate.

Tests:
- `a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`, all ε;
- `section_end_poses::along_the_miss_…`, 1e-9;
- `a_rigid_turn_keeps_a_slivers_volume`, 1e-9 and 1e-12;
- `split_seam_vanishing_tilt`, 1e-12.

## Moved (2026-10-28, SPLITDOOR)

- Moved to HELDRECORDS (`work/heldrecords/`) by `git mv`, id and body unchanged: SPLITDOOR's seam cut put the records chain Ev ratified on PR 5967 on a track of its own (`work/README.md` Track size).

## Re-banded P2 → P1 (2026-12-07, HELDRECORDS `heldrecords/split-3prime-gate`)

It blocks two P1 rows, `the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime`
and `the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build`,
and a blocker takes the band of what waits on it (`work/README.md`).

## 2026-12-07 — the mapping (`heldrecords/split-escalation-typed`)

- Today, with the census search off at the split's door, none of the four tests reaches an in-band census reading. Run locally at their ε on the merge base, all four build: the grazing vertex at 1e-9 and 1e-12, `along_the_miss` at 1e-9, the rigid turn at 1e-9 and 1e-12, the seam tilt at 1e-12. The grazing vertex is red at 1e-6 on a join refusal ("2 section ends found no partner"), which GREEN's `main-red-the-grazing-plane-splits-quadrature-pad-passes-its-ceiling-at-psi-30` already records.
- The fold was there all the same. `AtRestBody::validate` returns `confirm_only`'s refused findings whole. `split` mapped them, at both of its finish sites (the sort's `Fed::NotFinished` and each side's `AtRestPolicy::finish`), to `ResultNotAtRest`. The Boolean mapped them to `ResultInvalid`, at the same two sites in `ops.rs` and in `nary.rs`/`material.rs`.
- Now `NotFinished::census_escalation` reads a refusal as the census's escalation where every finding is an in-band reading with a margin (`CensusEscalated`; `CensusUnsupported` of `ContactRefusal::Escalated`, `ChartRegionError::Escalated`, `ContainError::Escalated`), and carries the first. The split refuses `SplitFinishError::ResultEscalated { side, escalation: CensusEscalation { decision, cause }, findings }`. The Boolean refuses `BooleanError::Escalated { decision: BooleanDecision::Census(decision), diag }`. A fault beside it keeps the old variant.
- Pin: `splitting::gate_reads_carried_records::a_side_whose_census_reads_in_band_refuses_as_the_escalation` (two blocks `3ε` apart holding a face–face record, split by a clear plane: `Touch`, `plane_eq_offset`, margin `3ε`). Unit row: `finish::tests::a_refusal_is_an_escalation_only_where_every_finding_reads_in_band`.
