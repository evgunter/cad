---
id: the-conic-plane-root-solve-has-three-homes
kind: issue
title: Two sites still solve a conic against a plane with their own clamped acos: rim_wedge crossings and sweep blend surgery
status: open
opened: 2026-10-06
priority: P3
cost: E
---


## What

Three functions solve where a conic, or a cone's generator family, meets a
plane with the same closed form: a sinusoid `D + R·cos(θ − φ)`, a phase
`φ = atan2`, and roots at `φ ± acos(clamp(−D/R))`. Each one decides on
its own what the tangent arm (`R − |D|` within the band) means:

- `geom_brep::curve_face::plane_crossing::conic_plane_meet`, the split's and the
  Boolean sweep's crossing lane. Its graze arm (`plane_crossing_belly_graze`
  `Zero`) took `acos` of the residue's ratio. Inside the conic, that
  placed the one root on a residue crossing √(2ε/R) rad off the
  extremum. Since `cleave/inband-graze` (PR 4179) it places the root at
  `φ` or `φ + π`, on the side `plane_crossing_graze_side` decides.
- `geom_brep::intersect::plane_cone_section`, apex lane. On
  `pn_apex_section` `Zero`, `ApexTangentLine(gen_at(phi + delta))` still
  takes `acos` of the residue's ratio. Measured: with the plane dipped
  5e-10 in, the line is 2.4e-5 rad off the tangent generator
  (`work/germ/a-plane-cone-apex-tangent-reads-a-residue-generator-off-the-tangency.md`).
- `topo::rim_wedge::crossings`, `Locus::Rim` arm. It keeps both
  `alpha ± delta` candidates whenever `|ratio| − 1` might not be
  positive, then filters them by `on_locus`. Near tangency both residue
  roots can survive as two cuts on the locus about √(2ε/R) apart. Not
  measured: no pose has been built.

## Proposed home

Put one sinusoid-root door in `geom_brep`, beside `Conic`. It takes `(D,
R, φ)` and the band, and returns `Miss`, `Graze(θ)` with θ = φ or φ + π
from the decided sign of D, `Secant(θ₁, θ₂)`, or the escalation. All three
sites would read its arms rather than solving the ratio themselves. The
crossing lane's arm is the reference, and its rows
(`geom_brep::curve_face::plane_crossing::tests::belly_graze_trio`,
`an_interval_graze_root_is_as_tight_as_its_phase`) can move with it.

## Found by

CLEAVE's review of PR 4179 (MUST 1), from `cleave/inband-graze`'s sweep.

## Since filed

The apex lane's copy has its graze arm fixed (branch
`germ/pn-apex-tangent-generator`). On `pn_apex_section` `Zero` it returns
the extremum generator, `φ` or `φ + π` by the sign of `c`, and no longer
reads the residue's ratio. The line pair's clamped `acos` is unchanged.


Review r5152 of PR 5152 notes a difference in decision posture between
the two fixed graze arms:
- `geom-brep/src/curve_face/plane_crossing.rs` (`conic_plane_candidates`) decides the graze side as a named
  decision, `decide_nonzero("plane_crossing_graze_side", …)`.
- The apex lane (`geom-brep/src/intersect.rs`, `pn_apex_section`'s
  `Zero` arm) picks it on the raw sign of `c` with `copysign`, on the
  argument that `pn_aperture_sin`'s guard keeps `|c|` past about
  `Kε/extent`.

That argument thins at EPS_MIN with a lever near 1 km and
`CAD_AMBIGUITY_K` near 1, where the bound reaches about `K·u`. There the
f64 arm could pick the wrong side silently; the miss is bounded by about
`2Kε` at the lever. The Interval arm widens to both generators instead.

The one home this item proposes should take the decided form.

## More copies (PR 6488 review, R2)

The same sinusoid solve, `atan2` of the two amplitudes for the phase and `acos` of the offset's ratio for the half-width, is also spelled at:
- `crates/topo/src/ring_path.rs` `plane_roots` (~:1849-1850, `cb.atan2(ca)`);
- `crates/topo/src/shell.rs` `cut_counting` (~:4979-4983, `b.atan2(a)`);
- `crates/topo/src/offset_axial.rs` `solve_corner` (~:1683-1684, `b_co.atan2(a_co)`, `cos_d.acos()`);
- `crates/geom-brep/src/curve_face/circle_roots.rs` `FirstHarmonic::conic_off_plane` (~:241) and `harmonic_crossing` (~:432), now in the same directory as `crates/geom-brep/src/curve_face/plane_crossing.rs`'s `conic_plane_candidates` and `span_roots`, with nothing in either naming the other.

## What remains (2026-12-24, tracker clean-up)

The shared home exists: `geom`'s conic polynomial (`height_along`, `crest`, `roots`) and `geom_brep::curve_face` (`circle_roots.rs`, `plane_crossing.rs`). The crossing lane, the shell cut and the cone's apex lane read it or place their graze at the extremum. Two sites still solve the sinusoid by hand with a clamped `acos`: `crates/topo/src/rim_wedge.rs` `crossings` (the `Locus::Rim` arm, whose near-tangent residue pair is the risk described above) and `crates/sweep/src/blend/surgery.rs` (about line 4128).
