---
id: a-spans-projection-is-read-from-its-own-start-and-charges-nothing
kind: unit
title: A span's projection, overlap and pierce are read from the span's own start, and the census's span charges and their precision refusals go
status: closed
opened: 2026-12-18
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
refs: [8333, the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary, rounding-pads-on-well-conditioned-formulas-are-deleted, a-vanishing-sine-is-posed-at-the-band-before-any-division, the-admission-floor-is-a-distance-budget-at-the-box-diagonal]
branch: oneround/span-projection
pr: 9599
closed: 2026-12-24
---


U9 of the re-posing census (`analysis/oneround/reposing-census/units.md`,
"U9", and `sites.tsv`, on `oneround/reposing-census` at `a2addf0122`),
under Ev's answer on PR 8299 (nothing at `f64` holds a rounding bound; a
charge goes with its site's re-posing). It waited on PR 8333, which edited
`census.rs`, and was dispatched when that PR merged (2026-12-18).

**Sites** (the census's names; it predates about 4,700 commits of main, so
the lane re-locates each):

- `topo::census::{span_charge, charged_cmp, span_cmp, projected_overlap,
  pierce_span, residual_charge, span_reach}`;
- `topo::validate::{lines_meet, gaps_apart}`;
- `geom_core::one_line`'s `noise` (`on_one_line!`, `OnOneLine::{overlap,
  gap, apart}`);
- and three `census.rs` sites other units left here: U1's
  `census::Stretch::closest`'s `less`, and U5's `census::{gap_from_ends,
  reach_from_end}`.

**Re-posing** (the census's reading, to be checked):

- a projection onto a span's line is read from the span's own start, by
  arc length from there, removing `span_reach`'s world-origin term
  `|p₀| + len·|t|`;
- the pierce parameter `r0 / (r0 − r1)` is read only on the straddle
  pose's definite arm;
- `one_line`'s overlap then decides plain values;
- `span_charge` reads `rounding_charge(1)` as a per-metre rate, a held
  rounding bound. It goes, and with it the precision refusals
  `SPAN_ORDER_CHARGED`, `EE_OVERLAP_CHARGED` and `SPAN_ROUNDING` (and
  `BooleanDecision::LineSpanPrecision` if nothing else reaches it).

CENSUSREAD's `the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary`
is this unit's pierce row: the lane folds it in and closes or narrows it.

**The admission floor.** Until `the-admission-floor-is-a-distance-budget-at-the-box-diagonal`
lands, no charge is deleted whose chain is not shown, by its family's
interval test, to fit under main's floor; a chain that fits only under
PR 9580's `32·u·D` is listed, and the PR then merges after the floor unit.

**Expected to move:** `pm_census_ef_pierce_lever(_straddle)`, the census's
span order and overlap verdicts, and `validate`'s lines-meet. **Expected to
newly refuse:** nothing (the census's reading, unmeasured): km spans at ε
1e-12 now read, and a grazing edge within `Kε` places a crossing instead
of refusing. Counted base against head at the default ε, 1e-6 and the
least admitted ε; any class that newly refuses geometry someone is likely
to write naturally goes to Ev before this lands (Ev, PR 8299).

**Tier:** a single FULL review on Fable 5.2 (M; the re-posing is
mechanical per site, but a projection's origin and a pierce's arm decide
verdicts, and believing it takes the battery).

**Brief:** `briefs/span-projection.md` on `oneround/briefs`.
