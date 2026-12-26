---
id: main-red-a-seam-split-a-hair-off-tangency-builds-13-of-21-poses-since-the-quarter-turn-trig
kind: issue
title: Main red: a seam split a hair off tangency builds 13 of its 21 poses at 1e-9 (it pins at least 18) since PR 8835's quarter-turn trig_at
status: closed
opened: 2026-12-13
closed: 2026-12-23
priority: P1
cost: M
branch: tesslie/seam-split-hair-off-tangency
pr: 10032
---


Filed by EMBEDSMOOTH's orchestrator (2026-12-13) while checking a slow-set
red that turned up in the dual review of PR 9132.

## What

`crates/sweep/tests/an_aimed_ray_from_far_reads_a_split_side_right.rs:190`
(`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`, slow set) fails
on main at its assertion at `:234`:

```
at ε 1e-9 at least 18 build: [CarrierRefused, CarrierRefused, CarrierRefused,
CarrierRefused, Built ×12, CarrierRefused, CarrierRefused, CarrierRefused,
Built, CarrierRefused]
```

That is 13 built of 21, against a pin of 18. It is not on the 2026-12-12 nightly's
red list (0ffc16afea).

## Bisect

`git bisect --first-parent` over main from 0ffc16afea to 3a2b54037b, running
that one row, gives **b856cf71d2, the merge of PR 8835**
(`tesslie/prism-corner-eps`: "trig_at reduces by quarter turns and sums the
series on the remainder"). Its parent 32b095c649 is green. The crate change is
`crates/geom-brep/src/props/trig.rs` (+ `props/quad/rotational.rs`). The failures
are `CarrierRefused`, so the changed trig enclosure is likely read by
the seam split's carrier (the section ellipse near tangency, semi-major
`1/sin ψ`).

## Next

Read which carrier read refuses at a failing pose, then decide whether the new
enclosure is wider than the old one there (a regression to fix in `trig_at`) or
whether the old pin relied on an unsound reading (re-pin with the reason).

## 2026-12-14: what PR 9159 (the arc-held section) changes here (CONIC lane)

PR 9159 does not change the count: 13 of 21 build on its base and its head
alike, with the same category at 19 poses. Two poses change their
refusal's reason:
- `φ ±0.9434782608695653`, `ψ 1e-7`, `L 0`, sign `+1`, the 17th and 21st of
  the family;
- main reads `CarrierRefused`; `conic/polynomial` plus main reads
  `SectionUnresolved` (resolution `7.28e-8` past `ε/K`); PR 9159 reads
  `SectionUnresolved` too, its end pin reading the carrier's `ρ` across
  the plane's `1e-7` dihedral with the wall.

The input's miss there is `6.4576e-11`, inside the zero band: the stored
vertex is the plane's origin to the bit, and `6.5e-18` inside the wall.
So a fixer should not read these two as the input's. Their refusal is
the kernel's, and
`work/conic/a-section-end-pin-reads-its-miss-along-a-grazing-ruling.md`
holds the re-posing that would answer them.

## Closed (cross-program sitting, PR 10032, 2026-12-23)

A regression in `trig_at`, fixed there. Re-measured on 1b6a80641a: 13 of
21 still build, with the six failing poses (the 13th azimuth at `ψ 2e-7`,
both offsets and normals, and the 8th and 9th azimuths at `ψ 2e-7`) all
`VolumeUncomputable`, the cylinder wall's `props_chart_junction_closed`
escalating at `3.38e-9` past its slack. The junction's ends are the seam
ellipse's, `t ∈ [−1.08e-3, 1.85e-4]`, whose height channel's `cos t`
coefficient is `−5·10⁶` (`1/tan ψ`). `trig_at_limit` read `cos t` there
`2.11e-15` wide, about 19 ulps: `props::trig::series` summed its ten terms
one by one, and each inexact sum paid an outward ulp of `1` however small
the term. Times `5·10⁶` that is a `1.2e-8`-wide height at each end. The
old double-angle `trig_at` read those small offsets by a degree-8 series
pair a few ulps wide, so the new enclosure was wider exactly where an
offset needs no quarter turn. No old pin rested on an unsound reading.

`series` now sums in Horner form from the tail out, so only the outermost
step pays an ulp of `1`: under `3·ulp(1)` within an eighth turn. Sound as
before, since an interval evaluation of any form encloses the range and
the tail factor `[0, 1]` stands for the dropped terms pointwise.

After, by ε (`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`):
- 1e-9: 19 build; the 17th and 21st poses (`φ ±0.9434…`, `ψ 1e-7`) refuse
  the split at the section end's pin (`SectionUnresolved`, margin
  `2.22e-9`), the kernel's reason the 12-14 note gives, held on CONIC's
  `a-section-end-pin-reads-its-miss-along-a-grazing-ruling`. The floor is
  re-pinned from 18 to 19.
- 1e-6: 8 build, 13 refuse the split, unchanged by the fix (floor 8).
- 1e-12: none build, 3 `CarrierRefused` and 18 refused, unchanged by the
  fix (floor 0); the test's comment, which said all 21 refuse on the
  ellipse's rounding, now says so.

Pinned by `props::trig::tests::a_small_offsets_trig_is_a_few_ulps_wide`
(fails at main's 19-ulp reading) and the slow row's floor of 19. The
census beside it passes at all three ε.

Sweep, for an interval series summed term by term, in `geom-brep`,
`geom`, `geom-core`, `topo` and `interval-transcendentals` (alternating
and Taylor series, `factorial`, term-accumulation loops): no sibling. The
double-double series (`curve_face::conic_oracle::cone_cut::sin_cos`,
`curve_face::window_rows::asin_dd`) pay no per-op pad; `less_sin_series`
is already nested; `carrier_net::sin_cos_series` reads the backend's
`sin_cos`.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
