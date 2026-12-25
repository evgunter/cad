---
id: a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap
kind: issue
title: A steep ellipse's twelve-band finger (k = 60) passes its pad ceiling at ε 1e-6 and escalates the census pierce-span straddle at 1e-12
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [8886]
---



Found driving PR 8886 (`an-ellipse-arcs-span-is-levered-by-its-global-speed-floor`)
green. With the merge's pcurve span check and the tier-3′ census's
length floor both reading an ellipse arc at its own speed, the steep
ellipse's band-apart pose builds every op at its closed form at both
`k` (`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`).

## What

At `k = 60` (the finger `12ε` wide, ε = 1e-9) every op, both operand
orders, passes `validate_closed`, the geometric certificate and the
operand check, and measures its closed form to the last printed digit,
but `validate_pseudomanifold` returns one
`CensusEscalated { Indeterminate { predicate: "curve_carrier_gap", margin: 6.0008e-9 } }`
(band 1e-9 / 1e-8; a probe on PR 8886's branch, run 48519298379). The
gap is decided in `geom::curves::on_carrier` (`crates/geom/src/curves/on_carrier.rs:197`
and `:250`), on a section edge's point against a carrier it is not on;
`6ε` is half the finger's width, so the census is likely asking whether
the finger's `12ε` arc lies on one of the notch walls' planes.

`k = 10` (the finger `24ε`) passes tier 3′: every op is `SOUND`.

## Done when

Read which pair the census asks about and why its gap meters at half
the finger, then either decide it (the arc's true distance from a wall
it does not lie on is about `12ε` along the flank) or name the door's
limit. The row's `k = 60` arm then reads `SOUND` or a named refusal.

## 2026-12-23: the row is red at ε 1e-6 and 1e-12, pinned there (GREEN lane C)

`sweep::all band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form` (slow set) passes at the default ε only. Nightly run 51255719130 (main `d35fffba5b`) and a hosted probe on main `8ede41aa2c` read, at `k = 60`, `A ∪ B`:

- **ε 1e-12**: tier 3′ escalates twice, not at the carrier gap alone: `pm_census_ef_pierce_span_straddle` on an enclosure `[0, 1.0992e-11]` against the band's 1e-11 escalation, beside `geom::CarrierRead::Gap` at `6.0049e-12`.
- **ε 1e-6**: the result measures `892.4802115 ± 5.68e-4` against the closed form `892.4802157`; the pad passes the row's ceiling of 1e-4 at that ε.

It has been red on both legs on every night that reached it since 12-11. It was born red: a probe at 1e-12 on PR 8886's merge `bdd073645c`, which added the row, stops at `k = 60` too, on the union's volume (`VolumeUncomputable`, `props_chart_junction_closed` at `3.61e-12`); that stop has since moved to the census. The PR gate runs slow rows at the default ε only. The row is pinned at both stops at their ε (GREEN), so it goes red the day either leg passes or stops otherwise. This row's question now covers the census pair at 1e-12 and the pad at 1e-6 as well as the carrier gap.

## 2026-12-23, later: since BOXFINISH PR 10022 the carrier gap no longer escalates (GREEN lane C)

A first-parent bisect on main (local, `CAD_TOLERANCE_EPS` set, the row run unpinned) puts the move at PR 10022's merge `e57ad2f35bd` (`boxfinish/an-undecided-ring-is-no-ring`); its first parent `b88d684b71f` reads as the section above. On `e57ad2f35bd` and on PR 10198's head (`a19cf3ab808`, main `6981e98ca8c`), at `k = 60`:

- **Default ε (1e-9)**: `validate_pseudomanifold` passes on all six ops (both orders), so each reads `SOUND`. On `b88d684b71f` each returned one escalation. This is what "Done when" above asks for at the witness ε. The row still passes there, now through its `SOUND` arm, so its `t3p=false` arm (`crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs:242`) no longer runs at 1e-9.
- **ε 1e-6**: the census passes too, so the union stops on its `SOUND` assertion (`:231`): `OK BAD t2=true t3p=true cert=true operand=true v=892.480211543 pad=5.7e-4 want=892.480215737`. The volume holds its closed form; the pad is past the row's 1e-4 ceiling at that ε, the one fault left.
- **ε 1e-12**: tier 3′ escalates once, at `pm_census_ef_pierce_span_straddle` on `[0, 1.0992e-11]`. The `geom::CarrierRead::Gap` entry is gone.

So the carrier-gap part of this row's question is answered at every ε. What remains is the pad at 1e-6 and the pierce-span straddle at 1e-12. The row's pins now read these two stops (GREEN, PR 10198).

## 2026-12-23: the pair, and the row's `k = 60` arm (RESTFRONT, PR 9830)

The pair was two arcs of the ellipse itself, either side of the finger's notch: one curve, `12ε` apart. `geom_brep::curve_pair` read them as one curve and asked a point halfway between one arc's end and the other's, in the notch, `6ε` from both. PR 10022 holds a foot past the span to the span (`Span::witness_params`), so no such point is asked. Tier 3's self-meeting arm (PR 9830) asks the same pair of the finger's face, and `one_curve_rows::two_spans_of_one_curve_meet_only_where_their_ends_do` holds it. The sweep row's `t3p=false` arm is gone: at the default ε both `k` must pass tier 3′ and read `SOUND`. The two pins above stay, the 1e-12 one now on that assertion.

## Title (2026-12-24, tracker clean-up)

The carrier-gap escalation that the id names is answered at every ε (PR 10022). The two stops in the title are what is left, pinned per ε in `crates/sweep/tests/band_apart_partners_on_a_steep_ellipse.rs`. "Done when" is each of them built or refused by name.

## 2026-12-24: the least ε row moves from 1e-12 to 1.37e-12

At the admission floor's least ε (`.config/least-eps`), `k = 60`, `A ∪ B` escalates the census once, at `topo::CensusRead::PierceCurveClear` on a margin of `-1.3033e-11` against the band's 1.37e-11 escalation. The straddle that 1e-12 read no longer escalates. The row's least-ε pin reads this stop; what remains is that margin and the pad at 1e-6.

## 2026-12-24: the least ε row builds

The pierce reads its place as computed (`a-spans-projection-is-read-from-its-own-start-and-charges-nothing`), so `CensusRead::PierceCurveClear` is gone with the span it was asked about. At 1.37e-12 every op at both `k` reads `SOUND`, and the least-ε pin is off. What remains is the pad at 1e-6.
