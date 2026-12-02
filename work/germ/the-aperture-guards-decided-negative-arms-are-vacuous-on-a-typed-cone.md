---
id: the-aperture-guards-decided-negative-arms-are-vacuous-on-a-typed-cone
kind: issue
title: The aperture guards' decided-negative arms are unreachable once a cone holds a HalfAngle
status: open
opened: 2026-12-02
priority: P3
cost: E
---


## What

GERM `[sizes]` stage S4 (PR 8014) made `Surface::Cone`'s `half_angle` a
`geom::HalfAngle`, strictly inside `(0, π/2)` by its one mint. Every
point of a held half-angle has `sin α > 0` and `cos α > 0`, so a sign
decision on either can read `Positive`, `Zero` at the band, or
undecided, and never `Negative`.

The aperture guards keep their rows (the stage's claim 2: the band fact
is the lever question's,
`work/germ/a-cones-half-angle-band-has-no-lever-where-the-surface-is-minted.md`).
Each still carries an arm, and a refusal sentence, for the margin
decided negative, which no typed cone reaches:

- `plane_cone_section` (`crates/geom-brep/src/intersect.rs`): the
  `outside` words of `pn_aperture_sin` and `pn_aperture_cos` ("the
  cone's half-angle is negative…", "…is past a right angle, outside its
  convention 0 < α < π/2");
- `coaxial_cone_sphere`, `coaxial_cone_torus` and `cone_cylinder_section`
  in the same file (`kos_aperture_*`, `kot_aperture_*`,
  `coc_aperture_*`), the same two sentences;
- `pair_section/cone_torus.rs` (`kt_aperture_*`) and
  `pair_section/cones.rs` (`kc_cone_aperture_*`);
- `SectionError::DegenerateOperand` and `SsiError::DegenerateCone` as
  those arms state them (`crates/geom-brep/src/ssi.rs`, the sample
  roster's `"cone"` entry among them).

## Rows that pinned the arm, removed with their fixture

A cone at `α = 2.0` cannot be stated any more, so the two rows that
drove the negative arm lost that half:

- geom-brep `germ_pose_gate::a_right_angled_cone_refuses_the_axis_normal_division`
  ("red if the guard's two decided arms collapse into one");
- geom-brep `intersect_table::cone_cylinder_convention_guards_and_wrong_lane`
  ("half-angle past a right angle").

Both keep their `Zero` half on a cone one ulp inside the end, and their
in-band twins. What `α = 2.0` is refused as now is pinned at the mint:
geom `surfaces::half_angle::tests::the_mint_refuses_what_no_half_angle_is`
(`PastRight`).

## The producers' refusal arms no input reaches but `Right`

Two producers map the whole of `HalfAngle::new`'s refusal into one
typed error, and only its `Right` half is reached; the `Zero` (and
`Negative`, `NaN`, `Unbounded`) halves are listed here with the guards'
negative arms rather than typed as invariants:

- revolve's `RevolveError::WallHalfAngle`
  (`crates/sweep/src/revolve/axis.rs`, `classify_segment`'s oblique
  line): the angle is `atan(|Δr|/|Δz|)` of two finite deltas, `Δr`
  read clear of the band's zero, so the quotient is a positive `f64`
  (a subnormal at worst) and its arctangent never rounds to zero, while
  the deltas are finite. No gate bounds a profile's coordinates (the
  deferred session box, D4 ¶4), so a delta that overflows to `∞` would
  reach `Zero` (or `NaN`): the halves are unreached by any model-sized
  profile, not by every one. The variant's doc says so. Its row pins
  `Right`.
- step-import's `estimate_cone` (`crates/step-import/src/recognize.rs`):
  `cone_pose` has already refused a slope that is not finite and
  positive, so the mint can refuse `Right` alone, and that one is
  reached by no patch either
  (`work/germ/the-recognizers-quarter-turn-cone-decline-has-no-reaching-patch.md`).

## Owed

Whoever answers the lever question, or S7's sweep of second places,
deletes the negative arms and their sentences, or says why an arm no
input reaches should stay; and types the producers' unreached halves as
the invariants they are, or says why one keeps its typed error.
