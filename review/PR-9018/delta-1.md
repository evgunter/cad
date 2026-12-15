# Delta read of PR 9018 (`oneround/pole-meter`), fix pass 1

Frozen head `b1bc379ff63ed8e1a24d506c8d64ff2aedb7069b` (checkout confirmed at that sha). The first review read `6f3b88f05b`. Its report is `review/PR-9018/report.md` on `oneround/review-pole-meter-a964db05`, and the fix list is `briefs/pole-meter-fix-1.md`. The lane's own commits are `db7c7e3e45..d991ef8800`. `b1bc379` merges main on top of them, and the delta below is `6f3b88f05b..d991ef8800`.

## Verdict

**MERGEABLE-AFTER**, on two small items, neither in the code:

1. Fix-list item 14: NOTE 1's figures go into the stacked part's row (`work/oneround/a-sphere-loops-cusp-and-a-pole-against-an-arc-are-decided-at-the-band.md`), with which reading `plane_side`'s callers take. On this head they are only in the PR body. The lane says the row is the orchestrator's, so the orchestrator can place them.
2. The fix list asked the lane to say whether it took Style 8 and 9. The PR body says neither. One line in the body closes it.

MAJOR 1 is closed. The refusal is gone, and the lifted row is green at all three ε. The reader the lead check guarded, `2·atan2(cross, lead)`, is still guarded, now by the arms. I reproduced the bound they give independently: the sweep stays under 4π/3, so the cut is at least 2π/3 away. The lead check's other exit, a whole arc with an unread circulation, is now an `unreachable!`. A factor-2 argument keeps it unreachable, and a probe aimed at it did not reach it. I found no class of valid bodies whose disposition moves without the body saying so.

## Per finding / item

| item | state | where | confidence |
|---|---|---|---|
| MAJOR 1 / 1(a) the bound stated at the site | FIXED | `curved.rs` `pole_turning` doc. The body gives a 60-digit measurement over four families. I reproduced it independently (below). | sure |
| 1(b) the row lifted | FIXED | `props_sphere_pole_arc.rs::a_pole_inside_a_small_arcs_circle_and_in_its_band_reads_its_side` is green on the head at 1e-6, 1e-9 and 1e-12 (executed). It is the review's body exactly: `bulb_with(u, 77, true)`. On `6f3b88f` it was red per the review's demonstration; I did not re-run that. | sure |
| 1(c) wrong side with the check gone | Not triggered | The body discloses an intermediate pass that read 20 wrong sides. Its cause was the lane's own band decision on the axis, not the check's removal. That pass was replaced by an exact sign. | likely (read) |
| 1(d) no audit row owed | FIXED | PR body. `props_sphere_pole_arc_leads` is grep-clean in `crates/` and `docs/`. | sure |
| 2 what newly refuses | FIXED (read) | PR body table: 25,246 bodies, 0 decided → refused, 0 wrong. I did not re-run the battery. | likely |
| 3 / MINOR 1 / Style 4 the bound's prose | FIXED | `pole_side`'s doc shrinks to one clause. `pole_turning` states 4π/3. See style D3: the doc states it as fact, and no row re-takes it. | sure |
| 4 / MINOR 2 rows for the foot | FIXED (M7a) / NOT TAKEN (M7b) | `a_pole_beside_a_small_arcs_circle_is_read_off_the_arc_at_its_foot` covers M7a. For M7b the lane argues equivalence: the axial term moves the direction by `h²/2ρ²`, about `(d/R)²/2`. I checked the argument and it holds. "near-equivalent" is gone. | likely |
| 5 / MINOR 3 span sign per ε | FIXED | Row 5's sphere is `min(10¹⁰ε, 400 m)`. The header states that at 1e-6 the row only passes. M4 not re-run by me. | likely |
| 6 / MINOR 4 README | FIXED | `crates/geom-brep/README.md:2092–2096`. The body names `8f176812a7` and the `-S` phrase. I did not verify the commit. See style D4. | likely |
| 7 / MINOR 5 / Style 6, 10 stale sentences | FIXED | `sphere_meridian_pole_margins` doc, `cert1_sphere_polar.rs:154`, `mesh12_saturated_span.rs` (the replica deleted, the row on production), `props_sphere_pole_side.rs:443`. | sure |
| 8 / NOTE 2 quarter-turn branch | FIXED | Took the plain read, `Quarter(0)`. | sure |
| 9 / NOTE 3 / Style 2, 3 | FIXED | `enum AgainstArc { Circulates, Clear, On }`. The axis is decided before the foot. Each escalation is named for the decision that was in band, and the unit row asserts the predicate names. | sure |
| 10 / Style 5 | FIXED | Renamed `..._within_eps_...`, with an in-band row (±3ε) beside it. | sure |
| 11 / Style 11 census | FIXED | The reviewer's families are run, and the battery's blind spots are stated. | sure |
| 12 admission floor | FIXED | One paragraph in the body: about 3 km. | sure |
| 13 / Style 1 F26 | FILED | Evidence added to `work/inside/sphere-trim-pole-interior-reads-a-collapsing-cosine-window.md`, the row that holds F26. | sure |
| 14 / NOTE 1 | NOT DONE (in the row) | The figures and the door (`sphere_pole_left` deciding on `plane_side`'s height) are in the PR body only. The unit row on the head lacks them. No body is given for that door. | sure |
| Style 8, 9 | NOT STATED | `plane_side` keeps its name, and `circulation` still returns `T`. | sure |

The review's MAJOR-1 probe was re-run on the frozen head: the lifted row is that probe. It is green at 1e-6, 1e-9 and 1e-12.

## New findings from the delta

No MAJOR and no MINOR.

**NOTE D1. The removed refusal's second exit is now `unreachable!` (`curved.rs:5213–5216`).** DEMONSTRATED not reached. Confidence: likely that it cannot be reached.
- `pole_turning` returns `Ok(None)` only for `(full, None)`: a whole arc, read Clear.
- `full` is `Turn::Whole`, which is `ρ·(τ − extent)` in Zero, so `ρ·gap ≤ zero`.
- Clear needs `arc_point_margin` definitely Negative. Its largest value on such an arc is at the gap's midpoint, `ρ·gap/2 ≤ zero/2`. That is Zero, so the foot is in span, and the pole is On or escalated.
- An overlong span, extent > τ, reads every direction in span.
- The probe: a one-edge loop on `notched_arc(0.01, inset, half, true)`, with its gap half-width at 0.499ε and 0.2ε. The pole's foot is at the gap's midpoint. Insets were ±3ε, 0.5ε and 9ε, at ε 1e-9 and 1e-12. Every case gave `Ok(Encoded(Positive))`: the north pole escalated or On, and the south pole decided. Nothing panicked.
- The invariant spans two decisions and lives in the panic's message alone. No row poses `(full, Clear)`.

**NOTE D2. The axis pose is the f64 sign of a norm (`props_sphere_pole_off_axis`, `curved.rs:5122–5126`).** BY-INSPECTION. Confidence: likely harmless.
- `Margin::sign_of(|â × (p − c)|)` against `enclosure_sign()` is never Negative. At f64 it is `== 0.0`.
- A pole on the axis up to rounding, in a tilted frame, therefore reads a noise foot.
- That is harmless. Every point of the circle is then a nearest point. The arms' `d < m` holds for whichever foot is read, and at the centre the bound is exactly the 4π/3 case.
- A NaN foot is still possible only where the cross product is nonzero while both dots are exactly 0. In that case `classify_as` escalates `props_sphere_pole_on_arc`, which is safe.
- Nothing at the site says why the noise foot is harmless.

## The bound, re-taken

`review/PR-9018/delta-probes/bound.py` (pure Python, independent of the code):
- A unit sphere, a circle of angular radius r from 1e-4 to about 1.5, a pole at signed depth `d = q·r` with q from −3 to 1.
- The gap holds the foot, with both ends at chord greater than |d|. Half the samples are driven to the boundary.
- The sweep is the image's total turning, read on a 400-segment polyline of the stereographic image from the pole.

```
$ python3 -I bound.py 20000
max sweep/pi 1.3329627153111747 (r=0.01625, q=0.99919, f1=1.04631, f2=1.04643)
```

The maximum is at a small circle's centre (q → 1), with 60° clear either side, as the doc says. So the `atan2(cross, lead)` reader stays at least 2π/3 from its cut.

## Style (delta only)

Questions exercised: Q1 (the `AgainstArc` enum against the `On`/`Clear` sites, and `sphere_region_material_sign`'s use), Q2, Q3 (by the probe), Q4 (who cites `props_sphere_pole_arc_leads` and `cos(dt/2)`; grep-clean in `crates/`), Q5, Q6 and Q7. Q8 is partial. `curved.rs` is about 8,000 lines, and I read lines 5061–5345 and 5420–5680 whole, plus the `pole_climb_rows` row. I did not read it end to end.

- **D3. `curved.rs:5243–5256`.** The 4π/3 bound is stated as a fact of the arms ("which keeps the image under 4π/3"). It rests on a measurement in the PR body whose script is not shipped, and no row re-takes it. The margin to the cut is wide, so little hangs on it. But fix-list item 3 asked that nothing measured stay without what re-takes it (Q6). Confidence: likely.
- **D4. `crates/geom-brep/README.md:2094–2096`.** "a pole's antipode in band of a great circle's plane reads": the re-worded sentence keeps the plane as the carrier of the question, which this PR retires. For a great circle the height equals the distance, so it is true. Confidence: unsure that it matters.
- **D5. `curved.rs:5213`.** A typed refusal became a panic whose justification is a message string (D1). It follows the crate's idiom. Confidence: unsure.
- **D6. The PR body's mutant table.** It lists "M6b the angles about `Quarter(1)`", but the code now uses `Quarter(0)`. So the surviving mutant is the old code, and the table could say so. Confidence: sure (cosmetic).

## The run on the frozen head

- **CI `48923094892`: success.** Step by step:
  - change filter: ok.
  - lint (fmt, clippy, gates): ok.
  - test (kernel): ok. 2,979 tests at default ε, then geom-brep at 1e-6 and 1e-12, 2,862 each.
  - slow set (the diff's tests): ok.
  - mesh budget meter: ok.
  - gate ok.
  - The rest were skipped by the filter.
- **closure `48923094901`: failure.** One red, `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`.
  - It is **main's** clevis audit red, fixed on main by `42fc0310e3f` (2026-12-12 20:18Z). That commit is not in `b1bc379` (03:00Z), so a merge of main clears it.
  - The other 14,011 tests passed. The "closure red reported" step was ok.

## What I executed, and what I only read

Executed, own `CARGO_TARGET_DIR` (`Compiling geom-brep` seen):
- The geom-brep rows matching `pole|span|sphere|meridian` (481) at 1e-6 (481 green) and 1e-9 (481 green). At 1e-12, 480 were green and one failed: `review_r1_rational_probes::probe_sphere_octant`. That is a slow-set rational NURBS patch run in the debug profile, after 290 s. It does not reach `pole_against_arc`, so it is not the PR's. I did not reproduce it on main.
- The `unreachable!` probe (D1), as a scratch row that was reverted.
- `bound.py` (above).
- The hosted run's job and step records, and the closure job's log.

Read only:
- The PR body's battery table and mutant table. I did not re-run the battery or any mutant.
- That the lifted row was red on `6f3b88f`, and the README commit's provenance.
- The `analysis/` census: not read, per the brief.
