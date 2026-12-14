---
id: a-rounding-bound-leaves-its-home-as-a-bare-scalar
kind: issue
title: A rounding bound leaves geom_core::running as a bare scalar, and a Rounded's fields are public
status: closed
opened: 2026-12-05
priority: P1
cost: H
pr: 8299
closed: 2026-12-11
refs: [8299]
---

Found by the review of `oneround/rounded-fields` (PR 8247), which moved
every hand combination of a `Rounded`'s `.error` it found into doors of
`geom_core::running` and stopped there: the doors that read several
bounds at once (`summed_bound`, `widest_bound`, `weighted_bound`,
`box_drift`, `euclidean`, `Tracked::net_drift`) hand the bound back as a
bare `T` or `f64`, and each caller combines it by hand one step later:

- `curve_face::circle_roots::harmonic_roots_as`: `at_root / slope + phase
  + rounding_charge(τ)`, `phase` the `summed_bound` of
  `implicit::circle_sphere_harmonic`, carried as `phase_error` and
  `phase_noise`;
- `pcurve_cache::incidence::anchored`'s slack: `slack +
  rounding_charge(2·reach)`, then over the chart's lever;
- `pcurve_cache::spline_incidence`'s floor: `gap − read − cut`;
- `curve_face::pose::harmonic_constant_as`: `a1 + noise`
  (`work/splice/a-coaxial-harmonics-constant-reading-widens-by-the-extremes-bound-by-hand.md`);
- `topo::boolean::slit`: `residual.abs() − noise`, `noise` being
  `FirstHarmonic::noise()` handed out of `geom_brep` by
  `conic_quadric_noise`.

`summed_bound([x])`, `widest_bound([x])` and `box_drift([[x]])` are each
`x.error`. `scripts/gates/rounded-bound-reads.sh` registers every such
exit with what combines it next, which records the shape without closing it.

The same holds of the per-value doors that return a scalar: 16
`magnitude()`, 7 `room()`, 7 `toward_zero()` and 7 `upper_end()`
production calls outside `geom-core` (counted by that review), most
followed by hand arithmetic in `piece.rs`, `half_angle.rs`,
`pair_section/gap.rs` and `intersect.rs`. And `Rounded`'s fields are
public: 34 `Rounded {` construction lines outside `geom-core` (tests
included) vouch for a bound formed elsewhere.

What closes it is a design: a bound that leaves the home as a type whose
arithmetic the home owns (a margin's door that takes the `Rounded`, as
topo's `Margin::less_floored` takes a cut; a sum or difference of
bounds charged by the home), and `Rounded`'s fields private to the home,
with the vouchers through a named constructor. It binds every caller of
`running` and the `Margin` doors, so it is weighed as a design fork
before it is built.


## From the confirming read of PR 8247's fix pass (2026-12-05)

Notes, none above NOTE, by the reviewer (`analysis/oneround/rounded-fields/delta-report.md` on `oneround/rounded-fields-review` at `a66cf20a7b`):

- The gate's `BOUND_DOORS` is a list kept by hand: each name is checked to exist in `running`, and nothing checks the list is complete, so the next door returning a bare scalar goes uncounted. The bare-rounding gate reads its doors from `running` itself.
- Exits the gate does not count beyond its header's own list: a door called with a turbofish, through a `use … as` alias, or through a fn pointer; a door or size entry relabelled `other` needs no note; a note is checked for presence only.
- The register's notes restate production expressions by hand and nothing reads them.
- `bare-rounding-sites.tsv` gained the reason `door` on five files; `implicit.rs` holds a `summed_bound` site and still reads `re-pose,far-centre`.
- `roots::rounded_readings` (one caller) and `spread_readings` are two four-line functions differing in one expression each; `net_drift` builds a `Rounded` with a zero value from its running drift to feed `box_drift` again.

## Closed

Closed unbuilt on Ev's answer to PR 8299 (2026-12-05: "1. yes, i want to
keep this principle 2. with re-posing is good"). Under
`[simple.conditioned]` nothing at `f64` holds a rounding bound, so a bound
that leaves `geom_core::running` gets no type: each charge is a site owed
a re-posing, and goes with it. The work is the row
`site-rounding-charges-owed-a-re-posing`. The gate notes above (the
hand-kept `BOUND_DOORS`, the exits it does not count) die with the doors
they count; until then they are that row's.
