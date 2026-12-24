---
id: profile-refusals-say-what-they-mean
kind: unit
title: The profile lattice's refusal text in one pass: the kernel-defect tags, the missing pending fillet, and the weld renders short of the shape guard
status: open
opened: 2026-10-26
priority: P3
cost: M
refs: [arc-carrier-refusal-register-misses-two-format-arms, degenerate-arc-chord-names-two-cases-under-one-kind]
---

One lane, one PR: the refusal-text rows PROFILEPROSE held, taken
together because they edit the same renders in `crates/profile/src/path.rs`
and `crates/profile/src/validate.rs` and re-pin the same rows of the
refusal census (`crates/editor-core/tests/refusal_concision_chains.rs`,
its `OVER_BUDGET` and `FILED_NO_RECOURSE` admissions).

## What it carries

The rows below were folded into this one on 2026-12-24; the spec for
each part is its *Merged from* section. The first moved to ROUND (below)
and is not carried:

- `profile-endings-say-lower-the-tolerance-and-route-by-name` — the
  turn refusal and `FILLET_OFFSET_LEVER_RECOURSE` stop saying "lower the
  tolerance"; `PathError::Escalated` stops routing its ending by
  predicate name.
- `constructed-tangent-joint-refusals-are-typed-kernel-defects` — the
  four arms that name the kernel alone, under ENCL's census
  (`a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids`), with
  the "(a kernel bug)" tags its Absorbed note lists.
- `path-pending-fillet-miss-renders-as-an-overdetermined-junction` —
  `take_pending`'s missing fillet and the two bookkeeping desyncs.
- `profile-arms-the-weld-renders-fall-short-of-the-shape-guard` —
  `ArcBelowSceneResolution` under the word budget, `InconsistentArc`'s
  repair labelled `Recourse:` and its `FILED_NO_RECOURSE` entry dropped.

## Not carried

Two rows on the same text stay open beside it, because each holds a
question a wording lane does not settle:

- `degenerate-arc-chord-names-two-cases-under-one-kind` — whether the
  kind splits; `docs/PATHS-DESIGN.md` rules the kind, so it is an `[ev]`
  candidate.
- `arc-carrier-refusal-register-misses-two-format-arms` — whether the
  register is checked against the code.

If either is decided before this unit is dispatched, it may join it.

## Done when

Every merged part's own acceptance holds, the census rows are re-pinned
with what moved said in the PR, and the touched renders' citations in
`crates/editor-core/tests/refusal_concision_chains.rs` point at
this file.

## One passenger claimed by ROUND (2026-11-06)

`profile-endings-say-lower-the-tolerance-and-route-by-name` moved to
`work/round/`, riding ROUND's P1 unit
`the-path-doors-escalation-carries-its-gate`: the closed decision type
it asks for is the repair ROUND's fillet-recourse rows need on the same
arms. The other three passengers stay here; the census rows both units
re-pin merge in whichever lands second.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

## Merged from `constructed-tangent-joint-refusals-are-typed-kernel-defects` (2026-12-24, tracker clean-up)

*profile: four path refusals name the kernel alone; a test-support fixture or an elaborator backstop reaches three, and a fillet leg's definite arm may be input's*

A child of the census in `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md` (as of main 5df6e6c854); why a typed `KERNEL_DEFECT_ENDING` is wrong in either D2 class is that row's "What" and "Shape of the work".

### Sites

- `crates/profile/src/validate.rs` `ProfileError` `Display`,
  `TangentJointOutOfRange` (~1394). Door: `Profile::validate` over a
  constructed loop. **Class 2, likely**: the lattice never mints such a
  joint. Only `ConstructedLoop::fixture` (`path/program.rs`, behind
  `cfg(any(test, feature = "test-support"))`, and absent from shipped
  builds) builds one.
- `validate.rs` `ProfileError` `Display`, `TangentJointOnFullTurn`
  (~1400). Same door. **Class 2, likely**, for the same reason.

The tests that pin them (`tests/tangent_joints.rs`
`an_out_of_range_constructed_joint_is_refused_typed`, and
`tests/one_segment_loop.rs`) move to `#[should_panic]`. So do the
Python tag rows in `pncad-py/src/tags.rs` (`tangent_joint_out_of_range`,
`tangent_joint_on_full_turn`) and their roster in `pncad-py/src/tests.rs`.

### Repair shape

- **Class 2**: `unreachable!` or `debug_assert` per `[failure.taxonomy]` rows 4–5, answering row 0 first; the tests that pin the text move to `#[should_panic]`.

Re-check each `likely` or `unsure` argument before acting on it; one that fails moves the site to class 1.

### Second-pass sites

(Census second pass, as of main 69ab780194: `## Census, second pass` in the parent row.)

- `crates/profile/src/path.rs` `PathError` `Display`, `UnderdeterminedLeg` (~2170) and `OverdeterminedJunction` (~2175), "(a kernel bug)". Door: `Profile` path elaboration. `OverdeterminedJunction` is **class 2, likely**: it is the elaborator's backstop, and the typed authoring surface establishes that a junction is bound once. `UnderdeterminedLeg` is **class 2, unsure**. It has 14 raisers, in `path/family.rs`, `path/onto.rs` (~161, ~210) and `path/arc_fillet.rs`. `arc_fillet.rs` uses it as a generic backstop for a dispatch that `path.rs` owns, which row 0 may answer by retyping. It also raises it in `map_refusal` (~459) on `LegDegenerate`, and the `fillet_corner_arm` gate's escalation of that arm has a user recourse (`FILLET_LEG_EXTENT_RECOURSE`). The definite arm should tell the same story, which would make it class 1. Probe it before any panic.

`path-kernel-bug-refusals-end-in-a-tag` closed into this row: its
repair was the shape ENCL retired, and its subject is the second-pass
pair above. Today both arms end in "(a kernel bug)"
(`crates/profile/src/path.rs:2174`, `:2179`), with no recourse marker.
`path-pending-fillet-miss-renders-as-an-overdetermined-junction`
(merged here) is the wrong-cause half of the same two arms: if they
panic, its sentences go with them; if one is class 1, its cause
sentence is still owed.

## Merged from `path-pending-fillet-miss-renders-as-an-overdetermined-junction` (2026-12-24, tracker clean-up)

*profile: take_pending's missing fillet refuses OverdeterminedJunction, and two fillet-bookkeeping desyncs refuse UnderdeterminedLeg*

### Finding

`PathError::OverdeterminedJunction` renders "the sketch junction at {site} is overdetermined" (`crates/profile/src/path.rs`); its one raise site, `take_pending`, refuses it when NO fillet is pending ("fillet resolution without an opened fillet") — a missing state, not overdetermination. `PathError::UnderdeterminedLeg` ("the sketch leg at {site} is underdetermined") is also raised for "a recorded fillet arc outside the chain it was recorded on" and "a recorded fillet arc whose segment is not an arc", which are bookkeeping desyncs.

Same shape as band's `BodyNotIntact` (PR 5021): one fixed cause sentence over sites with other causes. Found by that PR's §5 sweep.

**An unconfirmed lead, read but not reproduced (BOXFINISH's
constructed-loop fix pass, PR 8472, 2026-12-06).** PR 8472's reviewer
suspected (same on its base) that a tangent arc after a resolved fillet
arrival is built from the arrival anchor but stored leaving the
fillet's end. The reviewer's one probe (`toward, fillet, toward, to,
tangent, tangent_arc_to`) did not trigger it: `.to()` emitted the
far-end line and the arc started at the anchor and validated. Read
since: the one route where the tip's point is not the authored anchor
is `.to(anchor)` with an exact fit (`path.rs`, the far-end anchor's
`fit_out != Positive` arm), where the anchor is absorbed into the
fillet's end `t2`; that arm hands on `leg_end_tip(head, ..)`, the
chain's last vertex, and `tangent_arc_geom` builds from the tip's
`pos.at` (`PartialPath::dep`), so the arc is built from the vertex it
is stored leaving. The `Continues` and `Seam` arrivals push their own
vertex before handing on a tip at it. No route that splits the two was
found; not every caller of `resolve_fillet` was read, and no probe
reached the exact-fit arm. Unconfirmed.

## Merged from `profile-arms-the-weld-renders-fall-short-of-the-shape-guard` (2026-12-24, tracker clean-up)

*ProfileError's ArcBelowSceneResolution renders 117 words, and InconsistentArc states its repair unlabelled*

Found by `wire-census2`, whose PR welds the feature-tree census's
`Profile/` rows to `profile::ProfileError`'s arms
(`every_forwarded_arm_has_a_row`, `crates/editor-core/tests/refusal_concision_chains.rs:1366`). The arms the
roster turned up with no row render short of the standard
(`crates/profile/src/validate.rs`, `ProfileError`'s `Display`):

- **`ArcBelowSceneResolution`** (`validate.rs:1338`, `Display` at
  `:1469`) renders 117 words through the feature
  tree, over the 75-word budget, on `at` loop 0 segment 1,
  `ArcCheck::Landing`, margin 3e-10 and headroom 1e-9. Most of it is
  the recourse: "Recourse: move the profile nearer the origin, or
  author the arc with a smaller radius (a flatter arc stores its centre
  farther out); a coarser tolerance also reads it, and an arc the path
  lattice constructs is verified at its construction, so validating its
  loop with that provenance (a `ConstructedProfile`,
  `pncad::validated`) does not re-read it". The opening also reads
  "an arc whose its sweep does not carry …", a doubled determiner. The
  row stands on `OVER_BUDGET` (`crates/editor-core/tests/refusal_concision_chains.rs:106`) at a ceiling of 117 words,
  citing this file.
- **`InconsistentArc`** (`validate.rs:1327`, `Display` at `:1481`) states its repair without the label: "… its
  start vertex is off its carrier circle — author the arc through the
  path lattice, which stores a carrier consistent with its ends". On
  `FILED_NO_RECOURSE` under a comment citing this file.

### Repair shape

Cut `ArcBelowSceneResolution` to the budget (the provenance clause is
the candidate) and fix the determiner, then take it off
`OVER_BUDGET`. End `InconsistentArc` in a
labelled `Recourse:` and take it off `FILED_NO_RECOURSE`.

**2026-10-21.** The recourse's "a coarser tolerance also reads it" is
gone (`nurbs/scene-resolution-recourse`, D4 ¶1 (i)). The row now
renders 85 words and stands on `OVER_BUDGET` at 85, still over the
75-word budget, so the cut above is still owed.
