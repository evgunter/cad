---
id: spheres-meet-carries-a-negative-verdict-nothing-raises
kind: issue
title: "SpheresMeet carries a Negative arm nothing raises, and the Zero arms of SpheresMeet and CurvedSectorSideUnsupported print no margin"
status: open
opened: 2026-10-08
priority: P3
cost: E
---


Found by JOIN's `join/sphere-pair-whole-circle`, which cuts in the
circle two crossing spheres meet in off every edge (the sphere arm of
`boolean::ops::sphere_extent_scan`, `SphereCutIn`).

## What

`BooleanError::SpheresMeet { verdict: geom_brep::recourse::Refused }`
was raised at two sites in `sphere_extent_scan`: a decided-zero touch
(`Refused::Zero`) and a crossing whose circle the section certificate
placed inside both faces (`Refused::Negative`). The crossing is now cut
in, so only the zero site raises it, and the `Negative` arm is a state
the type admits that nothing produces. These readers still carry it:

- `SpheresMeet`'s `Display` (the "cross" wording);
- `boolean::offer_rows`' `BooleanErrorKind::SpheresMeet` row, which
  mints both arms;
- `editor-core/tests/refusal_concision.rs`' `SpheresMeet` fixture
  (`Refused::Negative { margin: -0.5 }`) and its `NO_TOLERANCE_PASSES`
  entry.

## What a fix owes

Narrow the payload to the decided zero (`Classified`), drop the
`Negative` reading from the `Display` and the offer row, and re-pin
the concision fixture on the zero.

Moved from HONEWORD to CLEAVETAIL on 2026-11-20, by `git mv`, when HONEWORD merged into CLEAVETAIL: HONEWORD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CLEAVETAIL carries.

## Merged from boolean-zero-arm-payloads-print-no-margin

(Filed by the ENCL implementer of `zero-arm-payloads-overclaim-and-print-no-margin`, from its sweep for Zero/collapse payload Displays.)

Since that unit, geom-brep's Zero-arm payloads print their margin and claim no size: whether a reading shows none is the ending's to say, from `geom_core::MarginDiag`'s one classification (D4 ¶1 (i): the margin rides the payload as data). The Displays below are on this program's ground and still read the arm instead.

### What

`crates/topo/src/boolean/mod.rs`, the Boolean error's `Display`:
- `Self::CurvedSectorSideUnsupported { verdict }`, Zero arm: "a direction leaving the pierce point runs too close to tangent to the face, or along too short an edge, for this tolerance to tell". Its words hedge correctly, but it prints no margin.
- `Self::SpheresMeet { verdict, .. }`, Zero arm: "touch within the tolerance, the smaller inside the larger". No margin.

### Repair shape

Print `verdict.margin()` in each Zero arm, as geom-brep's `CertifyError` Zero arms do.

### Also (PR 4976 review, a bare `Sign::Zero`)

`crates/topo/src/boolean/ops.rs`, the `sign("bool_sphere_cut_vertex", Margin::of((q - p).norm()))` reads at the cut's vertex: when neither end reads Zero, the refusal says "the cut's meridian meets a boundary arc at its end, off its vertices", stated as exact, with no margin. A `Sign::Zero` from `from_lo`/`to_hi` is band-decided, so "at its end" is a reading inside the zero band, not a proved meeting. Repair shape as above: carry the margin and say "not shown … (margin … m)".
