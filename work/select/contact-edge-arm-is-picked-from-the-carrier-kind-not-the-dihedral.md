---
id: contact-edge-arm-is-picked-from-the-carrier-kind-not-the-dihedral
kind: issue
title: sweep: attach_contact picks seam/transverse/smooth from the carrier KIND where the sweep verbs ask classify_dihedral first
status: open
opened: 2026-09-13
priority: P1
cost: H
pr: 7903
parent: onpair-has-no-incidence-lane-on-a-spline-adjacent-pair
---



## Finding

`attach_contact` (`crates/sweep/src/blend/surgery.rs`, the `is_seam` /
`transverse` flags read off the `ContactCarrier` just below the endpoint
reads) chooses which description ARM a contact edge takes — seam,
transverse `Intersection`, or the must-carry rule's smooth arm — from
the carrier's KIND: `SeamArc` is a seam, `Chord` and `TransverseArc` are
transverse, everything else is smooth. The two sweep verbs decide the
same question by METERING it: `extrude.rs`'s strut arm (`sweep_loop`,
`classify_dihedral(&s_prev, &s_next, mid, w_norm, band)`) and
`revolve/upgrade.rs::upgrade_intersection` (`classify_dihedral(&surf1,
&surf2, data.witness, data.extent, band)`) ask the first-order
classifier first — Transverse upgrades to `Intersection`, Smooth
descends to `must_carry_over_edge`, in-band escalates — and only then
store. Here the structural pair decides what a rule could decide, and
a carrier mis-tagged `TransverseArc` is described `Intersection`
unmetered (the transverse arm's own comment records that a cut-off arc
mis-described as a TANGENT intersection certifies and passes tier 3,
which is the cost stated from the other side).

Both BLEND-14 reviewers raised it (R1 Q1, R2 S1) and the unit did not
act on it: BLEND-14's spec fixed the seam and transverse arms as
ratified and `dihedral.rs` as untouched, and routing the arm CHOICE
through `classify_dihedral` is a design question for the program — the
surgery would then meter a first-order dihedral per contact edge (the
K cost, and a fourth site of the `classify_dihedral → must_carry` pair
BLEND-9 counted at two) where today it meters nothing on the seam and
transverse arms.

## Disposition

Open on BLEND's slate for the program to decide; not this unit. The
smooth arm is metered as of BLEND-14; what is unmetered is the CHOICE
between arms.

## Re-homed at BLEND's exit (2026-09-17)

Filed by BLEND unit 14's fix pass (a program decision, not acted on) and merged with that unit on 2026-09-17, after the cut branch was drawn; moved here at BLEND's exit walk. `attach_contact` is `crates/sweep/src/blend/surgery.rs`, CARVE's ground, and the walk's evidence names this row as the description rule's remaining structural decision.

## The premise, re-read on 2026-11-30

- **The verbs no longer call `classify_dihedral`.** They read the whole
  edge's wedge, through `swept::rest_by_wedge` / `topo::edge_wedge_description`.
- **The transverse arm is metered at the write gate.** It is not
  "unmetered", as the row says: `set_edge_curve` certifies a witness
  `Intersection` for transversality. Mis-tags refuse in four different
  shapes, and none of them stores a false description.
- **The fix this row proposes runs against D2.** Measuring the dihedral
  as the verbs do contradicts DESIGN `[edges]` (PR 5216): "a
  construction never classifies its own joins by measurement". SELECT's
  D2 build list retires construction-time classification (item 2 of
  `work/select/onpair-has-no-incidence-lane-on-a-spline-adjacent-pair.md`,
  "Blocker 2, decided").

## The question

Three designers converged on the following.

- **`ContactCarrier` is geometry only.** Its variants that differ only by
  a contact claim collapse.
- **The form is read by surface key.**
- **Every blend contact curve takes a structural selector.** That is the
  shared row, or a new second form: each wall's closed-form chart image,
  which need not be a row.
- **The certificate reads crossing vs touching** by the first-harmonic
  normal argument.
- **Admission is three-way.** A curve known in advance that cannot be
  admitted refuses typed, naming the lane. It never falls back to a
  witness.
- **The build is SELECT unit 2's.** This row re-homes there.
  `swept::rest_by_wedge` is interim under the same unit.

Sub-choices for Ev:
- whether any closed-form image on a plane is admitted as structural,
  which makes the answer independent of the plane's frame;
- the oblique corner arcs on a sphere, an open lane that refuses typed
  until it exists.

## Decided (Ev, PR 7903, 2026-11-30)

The converged design is adopted:
- `ContactCarrier` becomes geometry only.
- The form is read by surface key.
- Every blend contact curve takes a structural selector: the shared row,
  or a per-wall closed-form chart image.
- The certificate reads crossing vs touching.
- Admission is three-way, and nothing falls back to a witness.

Any closed-form image on a plane is admitted as structural.

**Sequencing.** Corner arcs on a corner ball's sphere switch to
structural only once the sphere-arc image lane exists. Until then they
keep today's path. Every other contact edge switches as soon as its
lane exists, so nothing regresses and no fallback is written into the
rule.

The build is SELECT unit 2's. This row moves to SELECT with it.
`swept::rest_by_wedge` is documented as interim under the same unit.
