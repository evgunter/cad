# Review: PR 11028, a column in band of a chart's side is read by the collapse

Frozen head `a6675c513d3`, base `3e21f127308` (the merge base). My rows are on `scalar/review-column-in-band` at `57d0112e27a`, one commit on the frozen head.

## Verdict: APPROVE-WITH-FIXES

The bound is sound everywhere I sampled it. A body with a seam in band inside its chart's side now goes through every door I tried and gives the closed-form answers. The mend stops short in one place: a column between half the band's zero and the whole of it inside a side is still refused, though one farther in and one nearer both certify. And the refusal that is kept in band is the worse of the two, against [verdicts.consumers]. Neither gap is new here, but the PR's text and its A4 row say otherwise.

## Findings

**1. MINOR, DEMONSTRATED, sure. A column in (½·zero, zero] inside a side is refused.**
- `side_of` answers Zero there, so `traversed_column` (`crates/geom-brep/src/pcurve_cache.rs:12214`) takes the side's lane. That lane pays the distance twice: once in the hull (the carrier is at `u`, the compared column at the side), and once as the snap.
- Measured on the chart's own exact column: at 0.49·zero the envelope is 0.98e-9 and it certifies. At 0.51 it is 1.02e-9 and is undecided. At 1.00 it is 2.0e-9 and is undecided. At 1.01 it certifies with envelope 0. It holds at both sides, and at ε = 1.4e-12, 1e-10, 1e-9, 1e-7 and 1e-6.
- It reaches a real door. `set_face_surfaces_describing` refuses a seam stated on its own wall at 0.55, 0.7 and 0.95 of the zero (`Escalated`, check `StatedImage`, `EnvelopeRead::Envelope`). At in-band distances it accepts it.
- The mint does not meet it in what I ran: at 0.7·zero it took the side column, and the body measured and combined correctly.
- The refusals are the same with the base's behaviour. What is new is text that says otherwise: the A4 row's name and doc ("however near", `crates/geom-brep/tests/interior_iso_column.rs:299`, `:348`). A4 tries only 0.25·zero under the band, so it cannot see this.
- Red rows: `a_column_certifies_at_every_distance_inside_a_side` (`geom-brep`) and `a_seam_under_the_bands_zero_inside_a_side_is_stated_on_its_chart` (`sweep`).

**2. MINOR, DEMONSTRATED, sure. `map_err(|_| in_band)` keeps the less useful refusal, and nothing pins it** (`pcurve_cache.rs:12228`).
- On a chart whose weights do not separate, 2·zero inside a side, the caller reads: "Envelope at sample 0 escalated: margin 2e-9 lies inside the ambiguity band … Recourse: loosen the tolerance, as a last resort; this refusal may indicate a kernel bug worth reporting".
- Clear of the side the same chart reads: "an interior column of a chart whose weight net varies in both directions … There is no way through yet".
- `docs/DESIGN.md` [verdicts.consumers] says a lane choice refuses only where its general lane is not yet written, "never a tolerance offer", and "never ends as a kernel defect at a build". The kept text does both.
- With the `map_err` removed, every PR row and all three `sweep` rows stay green, and my red row `in_band_of_a_side_weights_that_do_not_separate_are_what_refuses` goes green. Past the side in band it still refuses, in band.

**3. MINOR, DEMONSTRATED, sure. The `knots-f64-interim` gate is red from the A4 row**, which reads `knots_*_f64_interim()` twice. The author has reported this on the PR and has a mend. My `geom-brep` file adds two more such reads (218 → 222 with both), so convert those if you keep it.

**4. NOTE, BY-INSPECTION, sure. `docs/predicate-dimension-audit.md:477` is now stale.** It says that two definite non-zero `pcurve_iso_boundary` verdicts route the seam class to the collapsed row. An in-band verdict does now too.

**5. NOTE, BY-INSPECTION, likely. One reader asks in band whether a stored column is the side**: `iso_boundary_row`, called from `crates/topo/src/replace_face.rs:3300` when a fitted face is offset. An edge described on that chart by a column in band of its side can now be stored, and an offset would then end as `IsoRow { Escalated }`. Clear of the side it ends as `Interior`. Both refuse, so no wrong answer. I did not build such a body.

**6. NOTE, BY-INSPECTION, sure. The doc of `traversed_column` overstates one case**: "a value under the band's zero past a side is on it, and snaps". On a chart no wider than the band, a value a hair past the far side is in band of the near side first, so it goes to the collapse on the extension and pays no snap. A probe (width 2·zero, 0.4·zero past) certified with envelope 0.4·zero, which is its true miss, so the bound is still sound.

## Claims

1. **The bound is sound: held.** Four charts: plain, end spans of 0.7e-9, a full-multiplicity knot beside each side, and separable weights varying along `u`. Both sides, both scalars, six or five distances from 1.01·zero to 1.5·escalate, with the carrier on the column and 0.4·zero off it. Dense sampling was 501 stations. The bound held the dense miss every time.
2. **Nothing off the domain gets through: held.**
   - Past the side in band, refused. This includes a chart whose speed at the side is far below its sup, where the carrier is within the band's zero and only the domain check stops it.
   - A bracket that holds the side takes the collapse when one end is in band inside, and the side's lane when both ends are under the zero. Its bound covered the dense miss at both ends of the bracket.
   - A bracket reaching in band past the side is refused. So are wide brackets on the curved charts, but by the schedule's own enclosure (`MapResidual`), before the lane is chosen.
3. **"It is a lane choice": held, with one correction.** Both bounds are sound, but in band only the collapse can certify, since the snap alone exceeds the zero. So "either may be taken" is true of soundness and not of the answer. Finding 1 is the same fact under the zero.
   - What such a body answers now: a prism whose flat wall's chart runs in band past both seams, with the seams stated on that wall or on its neighbour. Tier 3 passes, it is `Embedded`, the mesh checks, and the volume is 5.5707965 ± 3.8e-6 against 4 + π/2. Union and subtraction with a box through the wall and over a seam all match their closed forms.
   - What it answered before: stated on the wall, refused at the describing door (`IsoImageRead::Boundary`). Stated on the neighbour, the seam took a fitted image. With the wall swapped in place, the measure went from 5.57079666 ± 6.4e-6 to 5.57079649 ± 3.8e-6; both hold the true value.
   - The readers I found that ask whether a column *is* the side compare exactly: `domain_side` (shared rows), `iso_bounded_domain` (clearance), and `trim_rectangle` (corners as meets). They read it as interior, as they do a clear one. Finding 5 is the exception.
4. **The kept refusal is the more useful: falsified.** Finding 2.
5. **The refusal past the side: held where the carrier leaves the chart too.** It reads "ChartIncidence … Recourse: move the geometry so the boundary lies clearly on the face it bounds", which a caller can act on. Where the carrier does not leave the chart (the slow side), the refusal is the side's own read, with the "loosen the tolerance … kernel bug" text.
6. **The rows.** Mutants, and the PR's or existing rows each turns red:

| Mutant | `geom-brep` | `sweep` | `topo` |
|---|---|---|---|
| base behaviour (refuse in band) | A4 ×2 | the three | none |
| always the side's lane in band | A4 ×2 | the three | none |
| the snap charged in the collapse | A4 ×2 | the three | none |
| no domain check | A4 ×2, `out_of_domain_u_star` ×2 | none | `a_line_through_measured_feet_enters_as_computed` |
| refuse where `measured_pick` passes on | not run | `a_seam_in_the_band` ×2, `an_in_band_stated_column_with_nothing_shown` | the new row ×2 |
| the collapse's own refusal kept | **none** | **none** | none |

## Style

Questions exercised: Q1 to Q7. The first two matter most.

- **`traversed_column`, `pcurve_cache.rs:12223` (Q7, likely).** The question put first is whether the column is the side, though on the domain the answer never matters: the collapse is exact there and at the side is the row's copy. Asking "is it on the domain" first would drop the double charge of finding 1 and the dropped error of finding 2 together. The two arms that call `collapsed()` differ only in that dropped error.
- **The A4 row, `interior_iso_column.rs:299` (Q3, sure).** It is named for every distance and tries three magnitudes, with the gap between two of them being where it fails. The class is a row over a banded choice that skips the stretch next to the threshold; I would look at other rows that use only `sqrt(zero·escalate)` and `0.25·zero`.
- **The docs of `traversed_column` (Q2, likely).** The new paragraph is about as long as the match it explains, and two of its sentences needed qualifying here (finding 6, and "the refusal is the side's", which at the door is usually the incidence's).
- **Other `side_of` callers (Q1, sure).** I agree with the PR's sweep: the other two are the arc rim's and have no second lane. `iso_boundary_row` (`crates/geom-brep/src/nurbs_iso.rs`) asks the same banded question without going through `side_of`, so it falls in the blind spot the PR states.
- **"A seam's column" (Q5, unsure).** The change also covers rows in band of a chart's `v` sides, since the lane runs on the transpose. The body does not say so, and no row tries one.
- **The comment on `measured_pick`, `crates/topo/src/pcurves/mint.rs` (Q4, sure).** Correct, and its mutant is pinned.

## What I executed

- Frozen head, own target directory: `geom-brep` `--test all`, filtered to the interior-iso rows and mine, at the default ε.
- A second worktree at the frozen head with the mutants behind an environment switch. The three `sweep` rows and their two files, the `topo` rows, my `sweep` rows and the other ε values ran there. With the switch unset the code takes the PR's path; "base behaviour" is that switch restoring the old refusal, not a build of the merge base.
- `scripts/gates/knots-f64-interim.sh` and `rustfmt` on my files.

My rows: seven tests in `geom-brep` and two in `sweep`. Three are red at this head on purpose (named in findings 1 and 2). The green `sweep` row takes up to 27 s, so it belongs in the slow set or needs trimming.

**Not run**: the crates' full fast sets (I started `geom-brep`'s and stopped it), workspace clippy, the other gates, `editor-core`, a build of the merge base, a row in band of a `v` side, an offset of a fitted face (finding 5), and my `sweep` rows at `Interval` or at any other ε. I did not look up hosted CI. The author's comment on the PR lists clippy and the doc gate as green, with the slow rows still to come.

## Deviations

- Disclosed: an undecided certificate passes on to the general image, as on main. Fine as it is, and now pinned.
- Disclosed: the arc rim's two `side_of` callers are left alone. Fine, they have no other lane.
- Silent: findings 1 and 2. Each owes a fix here or a tracker row.
