---
id: the-lens-witness-does-not-build-at-interval-at-1e-12
kind: issue
title: The lens witness (PR 9552) does not build at Interval at ε 1e-12: B ∖ A refuses a minted edge's line-chart incidence 8.5e-15 past the band
status: open
opened: 2026-12-19
priority: P2
cost: M
---


Filed by GREEN (lane C, `green/lens-and-crown`, 2026-12-19) from nightly run 50448586029 (main `819bd42a26`), where the row was red at ε 1e-12 and no open row held it.

## What

`sweep::all a_lens_cell_wide_past_its_ball::a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval` stops at ε 1e-12 before any pose is asked: the witness's own boolean refuses (`crates/sweep/tests/a_lens_cell_wide_past_its_ball.rs:118`, `witness`, the `B ∖ A builds` panic):

    CrossingInsertion { operand: A, edge: EdgeKey(3v1), source: DescriptionUncertified { edge: Minted, error: Incidence(IncidenceRefusal(Undecided { sample: 4294967295, cause: Indeterminate { margin: MarginDiag(Enclosure { lo: 0.0, hi: 1.0085265955705096e-12, tag: None, zero: ZeroWord(0) }), terminal_sliver: false, band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("pcurve_line_chart_incident") } })) } }

The minted edge's line-chart incidence is read in an enclosure that ends 8.5e-15 past the band's zero, so it is undecided. The same row passes at the default ε and at 1e-6, and the f64 row passes at every ε.

## Since when

Born red. Hosted probes (`probe.yml`, sweep, ε 1e-12, slow set) read the same refusal, word for word, on PR 9552's own head `f83b3782be`, on its merge `ab1880c866`, and on main `289bf39827`. The PR gate runs a slow row at the default ε only, so it never read the 1e-12 leg.

## What it asks

Either the witness builds at Interval at 1e-12, so the row asks its five poses there, or the row states why that ε cannot build this body. The refusing predicate is PCERT's (`crates/geom-brep/src/pcurve_cache.rs:15600`, `line_incidence`, the `pcurve_line_chart_incident` predicate), so a fix in the enclosure is PCERT's ground, while a re-posed witness is EMBEDCHART's. Until then the row is pinned at this refusal at ε 1e-12 (GREEN), and goes red the day the witness builds there or refuses otherwise.

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --profile ci --ignore-default-filter \
      -E 'test(=a_lens_cell_wide_past_its_ball::a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval)'

## Read 2026-12-26 (nothing run)

The refusal pinned today is not the one described above. The pin in
`a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval` is keyed
on `test_utils::least_eps()`, now 1.37e-12, and expects `edge: EdgeKey(7v1)`,
`Keyed(EdgeKey(7v1))`, predicate `geom_brep::ChartIncidence::Line`, and an
enclosure up to 2.656e-12, so about 1.29e-12 past the band's zero, where the
finding has a minted edge 3v1 at 8.5e-15 past it. The finding's upper end,
1.0086e-12, would be inside a band of 1.37e-12, so raising ε did not make the
row pass: a wider enclosure on another edge stops it.

What this makes the next step: a fix has to narrow 7v1's enclosure by about
half, not by a rounding. The site is `line_incidence` in
`crates/geom-brep/src/pcurve_cache.rs`, through `incidence_read_at`; the line
number above has moved. Reproduce at `CAD_TOLERANCE_EPS=1.37e-12`.

## Run 2026-12-27: the pin is red on main

At `CAD_TOLERANCE_EPS=1.37e-12` on main `e7b0488063c` the row refuses at the
same edge, `7v1`, by the same predicate, and its enclosure ends at
2.7167157412651393e-12 where the pin has 2.6558755195153543e-12. LATHE's
PR 11808 reads the same figure, so it did not move it. Which merge did was not
looked for.

## 2026-12-29: still red at its pin

On main `aae50539f22` at 1.37e-12: the same edge and predicate, the enclosure
ending at 2.7116087153518353e-12. The pin holds the figure to its last digit, so
it goes red with every rounding that moves. (EMBEDGATE)
