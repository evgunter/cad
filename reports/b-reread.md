# Review b — PR 9771 re-read, head 3e753eb62 (from 6fd14e1f0)

Probes: `scalar/review-recorded-end-b` @ `882b89cd4` (fix head merged in, probe markers re-added, one new ignored census `census_hard`).

## Verdict

**APPROVE-WITH-FIXES.** Both MAJORs are closed: no arc is short of the exact crossing anywhere I looked, at any scalar. What remains is pinning (N1), not soundness.

## Earlier findings

1. (f64 outward bound short) — **closed.** The 22 short cases now answer with arcs that hold (e.g. p=5, top=1e6, c=0.75, k=3: 147.9 mm against 50.9 mm; was 37.9 mm). My row is green.
2. (Interval arm short; filing incomplete) — **closed.** `past_the_end_reach` is gone; the 5 short Interval cases hold; my Interval row is green; the two work rows now say what the arms' arcs were.
3. (off end unpinned) — **closed**; row taken, green.
4. (weight guard unpinned) — **closed**: dropping `sup_speed`'s `positive` check reds `a_continuation_past_its_pole_shows_no_crossing`.
5. (topo mode green at base) — **changed**: now `refused == 0`. I did not re-run it against the base kernel.
6. ("No row reaches it") — **closed**; the work row records the 189 hits. One "No row reaches this refusal" remains (the gap refusal inside that arm); I did not reach it either.
7. (knot continuation doc) — **closed.**  8. (fixtures) — **closed** in geom-brep; I did not re-read topo's `ruled_region_rows` diff line by line.

## Falsify

1. **The bound is sound — held.** Same exact-oracle censuses, short arcs / end meetings: straight f64 0 / 7,227; straight Interval+dual 0 / 1,062; knot ×3 scalars 0 / 1,380; flattening on ground ×3 0 / 942; flattening at 1 km ×3 0 / 912; f64 hunt at 2e-13 and 1e-12 0 / 380 (was 22 / 652). By inspection the bisection needs no monotonicity: `crossed(out)` stays true, and the far end is decided past the band.
2. **The rounding charged is enough — not falsified.** By inspection `Σ|Bᵢ(1+x)| = (1+2x)ⁿ` exactly, so it bounds both the coefficients' own error and de Casteljau's outside `[0,1]`; metres divide by the larger divisor, which only shrinks the distance read. New census on forms that round hard (f64 + Interval, ε 1e-12 / 2e-13 / 1e-9): cylinder with its origin 640 m off, 1 km sphere, rings 100/0.1 (far origin) and 600/300: 0 short of 1,295 end meetings. Ring 900/0.1 and the degree-9 carrier (residual degree 18) refuse every case (`spline_composite_posed` / Touch) before the arm. **Not tried:** uneven weights (my oracle fixtures are polynomial), degree above 9.
3. **Positivity — held.** `sup_speed(&beyond)` refuses unless every weight coefficient of the whole continuation is proved positive, and every halved point lies inside it; row above reds the mutant.
4. **Interval — held.** No Interval answer in any census moved End → refusal (18 moved refusal → End). topo at this head, default ε: 5,629 / 5,629; sweep: 3,060 / 3,060 (ci profile, includes the Interval-named rows).
5. **What newly refuses at f64.** Straight crossings (sines 1 to 1e-5, four surfaces): 0 newly refuse, 292 refusals became End. Knot family: 0. Flattening ends, End → Tangency: on the ground 132 of the old Ends, all degree ≥ 5 (degree 2, 3: 0); at 1 km 102 (degrees 5, 7 at low tops; cubic 0); the ε=1e-12 hunt 272 (degrees 4–6). So only ends where the carrier is flat to order ≥ 4 at the surface; none an ordinary model has. Cost worth stating in the body: the ground cases at ε=1e-9 were answered soundly before and now refuse.
6. **Rows go red — partly.** Growth set to one: RED. Floor dropped: RED (2 rows). Unproved-sign arm zero reach: RED. Weight guard: RED. **Green:** halving skipped; opposite-sign (BRACKET_SIDE) arm zero reach; either arm answering a zero arc where `outward` has none.

## New findings

- **N1 · MINOR · DEMONSTRATED — the BRACKET_SIDE arm's arc and both arms' refusal are unpinned.** `walk.rs` `near_end`, the two `end_or_window(…, outward(…))` sites. Zero reach on the BRACKET_SIDE arm: green on 73 geom-brep and 326 topo tests. `outward(...).or(Some(zero))` (the refusal dropped): green on the same for the BRACKET_SIDE arm, and on geom-brep for the unproved arm (topo not run). The work row `the-walks-unclosed-and-stretch-end-arms-have-no-row.md` already says the first has no committed row, so this is filed; a census case that reaches it is named there.
- **N2 · NOTE · DEMONSTRATED — the halving is unpinned.** Returning the whole continuation's reach is green on geom-brep and topo. It errs long, so it is precision, not soundness.
- **N3 · NOTE — Falsify 5's ground cases** (above): a sound answer became a refusal on degree ≥ 5 flat ends at unit scale.

## What I ran

Seven censuses at this head against the logs from 6fd14e1f0 (≈ 64,000 walks); my two formerly red rows and the unit's 13 end rows (green); 8 mutants on geom-brep (73 tests), 3 of them also on topo (326 tests); topo and sweep ci-profile suites at default ε. **Not run:** ε=1e-12 suites, tour, the slow set, hosted CI.
