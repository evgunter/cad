# PR 12530: what becomes of each finding

Reviewed at b124403744a (one FULL review, no MAJOR). The report is below, whole.

| Finding | Decision |
|---|---|
| MINOR 1, no row guards the middle's offset | **Fix**: the row draws edges with a harmonic part, far from zero too, and is shown red with the offset at `f64`. |
| MINOR 2, the middle alone does miss | **Fix**: the row draws short near helices, and is shown red with the middle at `f64`. Body and row doc corrected. |
| MINOR 3, a helix and a harmonic image miss in use | **Body and tracker row**, with the reviewer's counts and the range that each count was drawn over. |
| MINOR 4, more places of the shape in this file | **Tracker row**: added, and no count of the class is given. |
| NOTE 5, four of 3,000 drawn faces are refused that main accepted | **Kept as it is**: main's displacement left out its own rounding. The body gives the numbers, and says "no answer differs" of the corpus alone. |
| NOTE 6, a bracketed limit's pad is zero where the integrand vanishes between the midpoints | **A row in boxwidth, P1**, one with Q1's. First one check here, whether a whole face's enclosure misses by it. If one does, it is P0. |
| NOTE 7, `series`' and `trig_at`'s docs | **Fix**, with the reason that a wide offset is sound. |
| NOTE 8, `trig_at` above half of `f64::MAX` | **Body**, one clause. |
| NOTE 9, `holds` loose by a unit | **Fix.** |
| Q1, `harmonic_rule` is a second copy of the Taylor rule, and one spread is written five times | **The same row as NOTE 6**: one rule, whose pad reads over the hull, is the cure of both. |
| Q3, the row's time | Measured alone after its draws change, under 0.25 s or in the slow set. |
| Q6, `end_slack` | **Fix**: it uses `span()`. |
| Q6, the scan's row is P1 | **P2**: nothing there is shown to miss. |
| Q7, `trig_over`'s `off` | **Fix**: the parameter goes. |

No delta review: the cure itself does not change. The orchestrator reads the fix pass.

---

# Review of PR 12530 at b124403744ad89d78fedb0f4691a837728dbb6f8

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The new enclosure never missed: 0 misses in 600,000 of my own edges, where main's rule missed 8,965. The fixes are one missing test case, wrong statements in the PR body and docs, and the new tracker row's list and band.

## Findings

**MINOR 1. No row fails if the middle's offset goes back to `f64`.** DEMONSTRATED, sure.
- The offset is one of the three roundings this PR says it cures. I fed `trig_at` the rounded `mid(m) - a` in `harmonic_rule` (`rotational.rs`).
- My oracle then finds 1,412 misses in 150,000 edges. They are about 5% of harmonic images with exact limits at `t` near 1e3 or 1e6, plus 3 near zero.
- The author's row stays green, even at `CAD_FUZZ_EFFORT=50`. So do the `rotational` rows and the `curved`, `cover`, `trig` and `taylor` ones.
- The row draws only rims and helices, where trig is multiplied by zero. An edge with a harmonic part, away from zero, would close the gap.

**MINOR 2. "A piece's middle alone at `f64` leaves it green: the other's enclosure covers it" is false for the middle.** DEMONSTRATED, sure.
- With only the middle at `f64`, 43 of 9,314 near helices miss in exact rationals. They occur at every piece count (1: 13, 3: 7, 16: 8, 32: 7, 64: 8), and 42 of the 43 have spans under 1e-3.
- The row is green at effort 1 and red in 3 of 3 runs at effort 50. So that green comes from too few draws.
- For the width alone the claim held: 0 misses in 150,000.
- The code is right. The PR body needs the correction.

**MINOR 3. "In use it is the rim that misses, and the helix does not" is wrong about main.** DEMONSTRATED, sure.
- Main's rule misses helices at the counts a round uses, in exact rationals: 8 of 6,874 at 16 pieces, 3 of 7,025 at 32, 0 of 7,047 at 64. Three of those 11 have spans over 1e-3, e.g. `a=3.989`, span 0.87, 16 pieces.
- The author drew spans of 0.25 to 1.25 starting under 0.125, so "0 of 440,000" holds only for that draw.
- The body's table also leaves out harmonic images. Far from zero, main misses about 7.5% of those with exact limits, at every piece count.
- The same "none of 440,000" is in `work/boxfinish/an-edges-pieces-tile-its-span.md`, without the range it was drawn over.

**MINOR 4. The scan missed at least three places in this same file.** BY-INSPECTION, sure that they are of the row's shape; none shown to miss. The row names only `end_slack` here. Also bounds formed at `f64`, to nearest:
- `torus_edge_terms`: `pad = residual[k] + anchor[k]`, two upper bounds added, with nothing said to cover it.
- `Junction::slack`, which adds two `end_slack`s, and `Junction::gap`, which adds `VERTEX_SLACK * band.zero()`.
- `harmonic_edge_integral`'s `f_mag * wt` and `rim_terms`'s `(..).mag() * widths`, with both width sums. A factor of two covers these (a half width is owed and a whole one paid), but no comment says so.
- So "twelve" is not a count of the class.

**NOTE 5. Some faces do change answer, all of them synthetic and at the edge of their target.** DEMONSTRATED, sure.
- I ran 3,000 drawn cylinder faces under both rules in one build: thin bands, slivers, sine cuts, up to 200 turns, far parameters, long levers. 133 ended differently.
- Of the 128 whose transition I logged, 123 ended at the floor under both rules, on another round or at another width.
- **Four faces that main accepted are now refused at the floor.** One more needs round 6 instead of 5. In a separate run of 300, one needed round 3 instead of 2.
- Example: a helix band with `du=715`, `h=2.4e-5`, target 1e-9. Its displacement goes from 9.67e-10 to 1.07e-9.
- Greatest flux width ratio, new over old: 1.50 with parameters near zero, 1.86 far out.
- This is the honest price of the cure. The PR's "no answer differs" holds for the corpus it compared and is not a general property.

**NOTE 6. What `limit` leaves out is not always in the pad.** DEMONSTRATED, sure. Main has it too.
- The pad is `|f|` over the span between the midpoints, so it is zero where `f` vanishes there.
- With `u = v = t` and `t0 = t1 = [-0.01, 0.01]`, the reader returns `[0, 0]`. The integral from 0 to the bracket's end is -5e-5. At span 1e-3 it misses as well.
- `taylor::composite_by` reads its pad over the hull of the brackets and does not have this hole.
- `rim_terms`'s doc argues that the junction's corner pad covers the region for a whole face. I did not test that for this case. The module doc's "contributes `mag(f)·width` at each end" says more than the code does.

**NOTE 7. `trig_at`'s and `series`'s docs are not true of a wide offset.** DEMONSTRATED for soundness, sure.
- `series` says its one caller hands it `|r| < 6`, and `trig_at` says `|r| ≲ π/4`. Neither holds now that `off` may be wide.
- The result stays sound: 0 misses in 340,000 offsets, with widths up to 1e4 and including quarter boundaries, the reach, and enclosures of zero. I believe this is because a cosine or sine partial sum bounds the function for every `r`. The doc should give that reason, or bound the offset.
- The width statement holds nearby: within 20 rad and under 1.5 rad wide, the result was at most 1.11 times the offset's width.

**NOTE 8. The `pt(..)`-only callers are not quite bit-identical.** DEMONSTRATED, sure, harmless.
- `trig_at` returns the same bits for every `f64` I tried up to about 8.99e307, about 2 million comparisons.
- Above half of `f64::MAX`, `mid` overflows, so it now refuses where it used to return the whole circle. This is on the safe side.

**NOTE 9. The row's check is loose by under one unit.** BY-INSPECTION, sure, negligible.
- `holds` uses `floor(lo) <= T <= ceil(hi)`. For a whole number `T` the exact test is `ceil(lo) <= T <= floor(hi)`.
- It matters only where an end is under about 2⁻⁷⁰.

## The seven claims

1. **Holds.** 600,000 edges against a 70-digit closed form (mpmath). They cover five shapes, 1/3/16/32/64 pieces, both directions, bracketed limits, base trig up to 1e-3 wide, spans from 0 ulps to 40 rad, and `a` near 0, 1e3 and ±1e6.
2. **Not fully.** See findings 4 and 6.
3. **Holds.** 1,000,000 draws: the pieces are in order, adjacent, and the first and last ends are the limits. No length, `a > b` and non-finite limits read as on main.
4. **Sound.** See finding 7.
5. **True of the corpus, not in general.** See finding 5.
6. **True below 8.99e307.** See finding 8.
7. **The row can fail.** The units are exact, and by my arithmetic the largest value is about 2¹²⁴, inside `i128`.

Faults planted, with what went red among the `props::quad::rotational` rows:

| fault | red |
|---|---|
| main's rule whole; the span alone | the author's row, 5 of 5 each |
| width and middle both at `f64` | the author's row, 4 of 5 |
| sign of a rim's turn (mine) | the author's row, 5 of 5 |
| remainder over 48 instead of 24 (mine) | `a_swapped_plane_section_holds_the_closed_form` only |
| sign in `f''` (mine) | three band and ring rows |
| **width alone; middle alone; offset rounded; offset off by 1e-12 of itself; spread halved** | **none** |

The halved spread also gave 0 misses in 150,000 on my oracle, so I could not show that it matters.

## Style

Exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 only through `series`'s premise (finding 7). Q8 by reading the lane.

- **Q1, matters most: `harmonic_rule` is still a second copy of the Taylor rule.** `rotational.rs` `harmonic_rule`; `taylor.rs` `on_a_piece`, `composite_by`. Both now walk `pieces_between`, and `on_a_piece::<3>` is the same midpoint rule with its remainder. They differ on the middle (an enclosure here, an `f64` place with two enclosed half widths there) and on the endpoint pad (finding 6). `green.rs` holds a third copy, which the new row lists as having the same fault. *Likely.*
- **Q1: one spread about a middle is written out at least five times.** `trig_at` then `rotate(.., spread_cos, spread_sin)` appears in `harmonic_rule`, `trig_range`, `on_a_panel` (`spheroid_rim.rs`) and `over` (`aslant.rs`), and `trig_over` is a one-sided variant. *Sure.*
- **Q7: `trig_over`'s `off` never varies.** Both production callers pass `0.0`. It also stays an `f64` while `trig_at` beside it takes an enclosure. *Sure.*
- **Q6: P1 looks too high for `a-bound-formed-at-f64-is-rounded-to-nearest`.** The row says nobody has shown a miss. `work/README.md` puts "latent unsoundness" in P3 and interval work in P2. *Likely.*
- **Q6: `end_slack` was cheap enough to belong here.** The PR adds `TrimEdgeQ::span()`, and `end_slack` still forms `b - a` by hand in the same file. *Likely.*
- **Q2/Q5: the row's doc says "Nothing else covers a rounded place there"**, which reads as if the row guards all three roundings. It guards the span, and the width and middle only together (findings 1 and 2). *Sure.*
- **Q3: the row may be near the fast-set limit.** One run took 0.32 s wall, 0.23 s user, at opt-level 1, against a limit of 0.25 s. This machine was loaded, and the PR reports the hosted fast sets green. *Unsure.*

## What I ran, and what I only read

- **Ran:** `geom-brep`'s unit-test binary only, at opt-level 1: the `props::quad::rotational` rows, some neighbouring `props` rows, and my probes. `work.py lint` passes.
- **Old against new:** the old rule is a copy of main's code inside my probe module, not a build of main.
- **Seen and set aside:** `a_face_entered_for_its_side_reads_its_volume_wherever_it_is_placed` fails on and off under plain `cargo test` with threads, with no fault planted. It passes alone. I put this down to the lane's process-wide work counters, whose docs expect nextest's one process per test. I did not run it on main.
- **Not done:** no whole bodies through `sweep`'s public API. My faces go straight into `rotational_cut_face_rounds`, on the cylinder only. Sphere and torus faces were not compared old against new. No slow set, no other ε, and the author's 5,726-reading comparison was not repeated.
- **Only read:** the twelve listed places (a few of them), the callers in `topo`, and the PR's hosted results.

**Probes:** two local commits in `/home/user/rv-12530`, not pushed: `8fb0f8a6d39` and `6ea6c45e677`. They hold `crates/geom-brep/src/props/quad/rotational/rv12530.rs` and a fault switch read from `RV_MODE`. The second commit edits the production file to plant faults, so it must not be merged. The oracle scripts are in `/tmp/claude-0/s/409990480728/scratchpad/` (`oracle.py`, `trig.py`).
