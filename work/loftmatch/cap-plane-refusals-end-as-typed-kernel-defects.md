---
id: cap-plane-refusals-end-as-typed-kernel-defects
kind: issue
title: A loft refuses states its own validation rules out: LoftError's SeamStructure and SectionStructure, and section_slab's pole counts
status: closed
opened: 2026-10-20
parent: a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids
priority: P3
cost: E
closed: 2026-12-26
pr: 11335
branch: loftmatch/door-refusals
---

A child of the census in `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md` (as of main 5df6e6c854); why a typed `KERNEL_DEFECT_ENDING` is wrong in either D2 class is that row's "What" and "Shape of the work".

## Sites

- `crates/sweep/src/swept.rs` `CapPlaneError` `Display`, `Orientation`
  (~795). Doors: the extrude, revolve, sweep and loft verbs' `CapPlane`
  arms. **Class 2, likely**: the type's own doc says it is
  "unreachable from a validated profile; surfaced rather than trusted".
  Validation certifies the region's winding on the same plane the cap's
  Newell normal is read against.
- `swept.rs` `CapPlaneError` `Display`, `EdgeOn` (~801). Same doors.
  **Class 2, likely**, for the same reason.

`swept.rs`'s `a_caps_undecided_orientation_ends_as_a_defect` writes the
ending out as a literal, so a sweep for the constant does not find it.

## Repair shape

- **Class 2**: `unreachable!` or `debug_assert` per `[failure.taxonomy]` rows 4–5, answering row 0 first; the tests that pin the text move to `#[should_panic]`.

Re-check each `likely` or `unsure` argument before acting on it; one that fails moves the site to class 1.

## Second-pass sites

(Census second pass, as of main 69ab780194: `## Census, second pass` in the parent row.)

- `crates/sweep/src/loft.rs` `LoftError` `Display`, `SeamStructure` (~295, "kernel bug, not an input fault"). Doors: the loft verbs. **Class 2, likely**: a wall that validated re-wraps.
- `loft.rs` `LoftError` `Display`, `SectionStructure` (~300). **Class 2, likely**: `validate_loft` refuses counts first and the loft's match refuses sections it does not join (`SkinError::Match`), and a loopless section never leaves profile validation (`stacking_fold`'s doc).

- 2026-11-14 — **The first two sites are gone** (BOXFINISH `boxfinish/sweep-frames`): a sweep's cap is its station's frame, so `CapPlaneError` (`Newell`, `Orientation`, `EdgeOn`) and every verb's `CapPlane` arm, with `ExtrudeError::SidePlane`, are deleted. The two `LoftError` second-pass sites stand.

## Merged from `a-loft-slab-blames-the-user-for-a-pole-count-compatible-strips-rule-out`

`section_slab` (`crates/sweep/src/skin.rs`) refuses a pole-count disagreement as `SkinError::NotCompatible { section: 1, .. }`, with the recourse "make the section curves compatible first". Its strips come from `compatible_strips`, which puts every curve of a strip on one degree and one knot vector, so only a kernel bug reaches the arm, and `section: 1` is the pair's second row whatever the pair. Answer it as the two sites above: `unreachable!` or an assertion. `skin_parameters` and `skin_with` make the same check behind public doors, and stay typed.

**2026-12-24 (tracker clean-up):** The `CapPlaneError` sites are gone (2026-11-14 above); three sites remain, all in the loft and the skin.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.

## Closed

PR 11335. No validated input reaches any of the three, so each is an
`unreachable!` that says why, and `LoftError::SeamStructure` and
`LoftError::SectionStructure` are gone with their arms in the viewer and the
Python tags. `skin_parameters`, `skin` and `skin_with` keep the pole-count
check typed, behind public doors.

Left: `the-skins-inner-doors-refuse-typed-where-only-a-bug-reaches`.
