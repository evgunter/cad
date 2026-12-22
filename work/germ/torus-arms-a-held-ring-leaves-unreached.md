---
id: torus-arms-a-held-ring-leaves-unreached
kind: issue
title: Readers' torus arms that a held ring leaves unreached by any row
status: open
opened: 2026-12-02
priority: P3
cost: M
---



Filed by GERM's S3b lane (`germ/sizes-s3b`).

## Measured

S3b makes `Surface::Torus` hold a `geom::RingTorus`, decided `R > r > 0`
on the run's band where the torus comes to exist (the file's band at
import). The readers that re-decided the ring retired with their rows.
Some readers keep an arm whose only rows built a torus the band does not
read as a ring. Those rows can no longer be built, so S3b deleted them or
re-pointed them to a spindle sheet (`Surface::Spindle`), and the arms
stand with no row:

- **Tier 3's check 1 torus arm.** `crates/topo/src/validate.rs`, the
  `geom::ring_torus` read giving `ValidationError::DegenerateTorus` /
  `DegenerateTorusEscalated`, plus `Surface::representability_margins`'s
  torus datums. Its rows are gone:
  - `topo` `tier3_tests::check_1_names_the_analytic_datum_that_describes_no_locus`'s
    five torus rows;
  - `sweep` `verbs_arms1_annulus::a_planted_horn_torus_is_reported_by_tier_3`;
  - `sweep` `verbs_arms1_r1_probes::a_torus_on_the_ring_convention_boundary_escalates_at_tier_3`.

  `[sizes]` S7 retires the arm (the `[sizes]` build spec, `docs/GERM-SIZES-BUILD-SPEC.md`, deleted when its last stage merged; read it at `358240c112`).
- **The Villarceau tube-rate gate's rejected Zero.**
  `crates/geom-brep/src/pcurve_cache.rs`'s
  `pcurve_torus_villarceau_tube_rate` (`decide_positive`). Its one row
  was `geom-brep` `pcurve_villarceau::a_tube_rate_gates_rejected_zero_is_a_class_reading`,
  read on a torus whose tube (`1.8e-9`) lay in its band. No torus holds
  such a tube now. Whether a ring's tube-rate part can still read Zero
  for another reason (a circle's tilt) is not measured.
- **The chart arm's `R − r` floor.** `geom_brep::implicit::min_radius_of_curvature_toward`'s
  `(R − r).max(0)` reads a quantity the ring holds past the band.
  (`topo::chart_region::certified_arms`' torus gate on the same
  half retired in S3b's fix pass.) Its degenerate row now reads a horn
  sheet, through the sheet's own arm.
- **The dihedral reading's arm gate.** `geom_brep::dihedral`'s
  `dihedral_arm` decides the lever arm it is handed positive, kind-blind;
  a torus face's arm is its reach `min(r, R − r)`
  (`topo::boolean::face_reading::reach`), which the ring holds positive
  past the band, so on a torus the gate reads the tube's value again.
  It exists for an arm that can collapse (a cone's reach toward its
  apex). Retiring it for a held ring needs the lever to carry its
  witness. Found by `sweep`'s `bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
  under the margin watch, which leaves the tube unwatched.
- **The ℝ³ sweep's refused enclosure.** `geom_brep::ssi::exhaust`'s
  `UnsupportedCertificate`. Its row's zero-tube torus became a ring
  placed far enough off to overflow; the arm's text now names that
  cause.

## What a fix has to supply

For each arm: a row on a buildable input, or the arm typed as the
invariant it is (`[sizes]` S3a's lesson: a refusal argued unreachable
becomes a kernel invariant), or its deletion where the type closes it.

## Taken in part

GERM `[sizes]` S7 (`germ/sizes-s7`) retired the first bullet: tier 3's
check 1 torus arm, with `geom::ring_torus`,
`ValidationError::DegenerateTorus` / `DegenerateTorusEscalated`,
`geom_brep::TorusRefusal` and `Surface::representability_margins`. The
other four arms stand as filed.
