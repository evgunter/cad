---
id: ring-contact-and-sliver-split-endings-want-their-decisions
kind: issue
title: validate: three at-rest endings hold a margin and offer no tolerance: too_close, RingContactEscalated, and CensusUndecidable's text reason
status: open
opened: 2026-09-29
priority: P4
cost: M
---


(ENCL implementer, `work/encl/validate-own-close-levers-follow-the-d4-recourse-ruling.md`.)
The rule is D4 ¶1 (i)/(iv) in `docs/DESIGN.md`.

## What

- **`ValidationError::RingContactEscalated`** (`crates/topo/src/validate.rs`)
  is raised by check 9's gap decisions (`ring_outer_vertex_gap`,
  `ring_outer_locus_gap`) and its segment-window test, and carries only
  the `Indeterminate`. Its ending is `HOLE_INSIDE` alone, the lever
  `RingMeetsOuter` and `RingOutsideOuter` end in too, with no tolerance.
  The gaps pass on either nonzero sign, so a closed decision plus a
  two-sided `SizedPass` (PR 3390's `SizedPass::NonZero`) would let the
  in-band arm quote the tolerance below `|m|/K`.
- **`SliverDihedral { check: WedgeCheck::MaterialSide, .. }`** ends in
  the defect ending. For the cusp side that holds: its magnitude is
  the second-order margin one decision earlier classified positive. The
  pairing (`material_wedge_side`) no longer reaches it. It escalates as
  `WedgeCheck::MaterialPairing`, which ends with the arm's lever and a
  tolerance that decides it (`geom_brep::MATERIAL_PAIRING`, ENCL PR 4474).
  For `MaterialArmOutcome::Split`
  it may not hold either: samples that
  disagree about which end of the wedge an edge makes (`material_cusp_side`)
  are what a tangent edge whose curvature difference changes sign
  between samples gives, and moving the geometry reaches that. Decide
  whether the split is a definite refusal with its own lever, and give
  it that ending.
- `ChartRegionError::TouchingBoundary` and `DegenerateLoop` carry no
  margin, so their endings (`classify_chart_region`) name the lever
  alone; `DegenerateLoop` also covers a loop with fewer than three chart
  vertices, which no tolerance decides.

## Repair shape

A closed check type on `RingContactEscalated` ending through a
`SizedDecision`; a ruling on the split's story; a margin on the two
chart-region arms if their valued tighten is wanted.

## Split (2026-10-25)

The `MaterialArmOutcome::Split` ending (the second bullet, and the
"ruling on the split's story") is now
`material-arm-split-ends-as-a-hand-minted-invalid` (P1): its hand-minted
`INVALID` is what CLEAVE's `the-indeterminate-seal` waits on. This row
keeps `RingContactEscalated` and the two chart-region arms.

Moved from RESTWORD to RESTFRONT on 2026-11-20, by `git mv`, when RESTWORD merged into RESTFRONT: RESTWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## Merged from `census-undecidable-what-cannot-carry-a-valued-ending` (2026-12-24)

(CONTACT-10 implementer, `contact/10-contain-endings`; the rule is D4 ¶1
(i) in `docs/DESIGN.md`.)

### What

`ValidationError::CensusUndecidable { what: &'static str }`
(`crates/topo/src/validate.rs`) is the renderer of every
`census::Undecided` reason. CONTACT-10 carries the point-in-loop walk's
escalating decision into `Undecided::WitnessTooClose(Some(LoopDecision))`.
The escalation's margin (`Indeterminate`) could ride along too, but a
`&'static str` cannot hold the tolerance it gives, so the reason ends in
the decision's lever alone. The same refusal read through
`classify_contain` ends in the lever plus "if this length is intended,
tighten the tolerance below m/K m".

### Repair shape

Carry the reason on the variant (`what: Undecided`, rendered by
`Display`) or widen `what` to an owned string. Then
`Undecided::WitnessTooClose` can hold the `Indeterminate` and end through
`ContainError::ending(Reading::AtRest)`. The field is read as a
`&str` by a dozen `topo` and `sweep` test files (`what.contains(...)`),
so the change moves those rows.

Moved from RESTWORD to RESTFRONT on 2026-11-20, by `git mv`, when RESTWORD merged into RESTFRONT: RESTWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## Merged from `at-rest-coincidence-endings-name-no-tolerance-value` (2026-12-24)

(PROPS' recourse-grammar lane, from
`work/props/coincidence-recourse-says-lower-where-d4-says-tighten`.)

### What

`topo::validate`'s `too_close(margin: Option<&MarginDiag>)` returns a
`&'static str`, so it cannot carry a number. PROPS' unit retired the
unvalued "lower the tolerance" arm from `geom_core::COINCIDENCE_RECOURSE`
and the two hand-spellings here followed it, which leaves the at-rest
reading naming the two LEVERS and no tolerance at all:

- `Recourse: declare the coincidence, or move the geometry`
- `Recourse: check the inputs that built this body, then declare the
  coincidence, or move the geometry`

That is honest — it offers no lever that does not exist — but it is less
than D4 ¶1 (i) allows. `Reading::AtRest` is a reading that MAY name a
tolerance, the arm is band-decided, and
the escalation that reached this classifier carries the margin and the
band that would value it. The one home for the valued sentence is
`geom_core::Indeterminate::ending(levers)`, which `geom_brep::recourse`'s
table and every escalation `Display` now compose.

### What would close it

Give `too_close` the escalation rather than its margin alone, and return
`Cow<'static, str>` from `Indeterminate::ending(COINCIDENCE_RECOURSE)` —
the same move `classify_mass_props`' props arm now makes through
`PropsCheck::ending`. Its callers inside `validate.rs` hold the
`Indeterminate`; the signature is what stands in the way.

### Why it is filed here

`crates/topo/src/validate.rs` is `restfront`'s by territory. PROPS' unit
edited `classify_mass_props`, `unnamed` and `too_close` in that file —
the three its own rows named — and announced the seam on this log; this
is the residue it did not take.

Moved from RESTWORD to RESTFRONT on 2026-11-20, by `git mv`, when RESTWORD merged into RESTFRONT: RESTWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

## Now (2026-12-24, tracker clean-up)

The declare offer this file quotes is retired, so `too_close`'s ending is the move alone. `own_close`'s doc argues that this is right where the refusal does not say which decision was in band; carrying the decision is what makes the tolerance sayable.
