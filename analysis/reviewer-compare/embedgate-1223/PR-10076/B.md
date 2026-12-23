Report B

**Verdict: APPROVE-WITH-FIXES.** No wrong certificate found. The fixes are unpinned conditions, one stale open tracker row and two comments. Head 32dcdd02e8c; line numbers are the head's.

## How I tested
- **Truth probe (claims 1–3).** 200,000 random `sign_on` readings beside an apex, checked against a truth sampled from my own chart formula. Radii 1e-6 to 1e3; ε 1e-6, 1e-9, 1e-12; horns, apples, lemons; posed frames; planes leaned 1e-13 to 0.3 and moved 0.1ε to 100ε; lo and hi meridians; rectangles up to 1e-3 past the apex. 2,484 `Curves` and 26,064 corner reads: 0 contradicted, either as side (beyond ε) or as the claimed bound (`κ·d²/2`, `rate·ρΔu`). The probe has teeth: dropping the `A` check, flipping the side or doubling κ gives 138 to 165 contradictions in 40k.
- **Bodies.** Needle, lower needle and circle at turns 3.0, 3.1, 3.14, 3.141592, π, π+1e-7, 3.15, 3.3; scales 1e-4, 1e-3, 30; ε default, 1e-6, 1e-12; apples 1e-3 and 1e-6 short of a horn. Every pair read `Embedded` or `Refused`, never `Crosses`. Short of π all certify at scale 1; past π all refuse.
- **Mutants.** Runtime-switched, on `beside_apex_rows`, the presentation row and three football rows.
- **Regression.** Topo lib: `injective::*` + `clearance::*` 960 pass, as the body says. 10 other lib reds, all in `reds.tsv`. The run timed out in `tongue_rows`.

## Findings

**MINOR 1. Half of the reach's condition is unpinned, and the row's stated red is not one.** `injective.rs:8004-8007`, row `:28329-28339`. Reading the cell's own span always (dropping the `lo < hi => clipped` branch) leaves the unit row, the three football rows and my 100-case reach probe identical. The row says "red, vacuous, if the cell's own span is read where the clip has room"; it stays green. Its `1e-12` and `1e-7` are also far from the boundary, which I measured at 16 ulps vacuous, 17 presented. sure, demonstrated.

**MINOR 2. `a.collapsed()?` is unpinned.** `:21601-21604`. Removed, every row stays green. It is what keeps a regular side's zero (a rim) from being levered with a curvature counted from the apex. The body's "each guard was removed in turn" does not cover it. sure, demonstrated.

**MINOR 3. An open row is now false.** `work/embedwalk/three-refusal-sites-of-the-embedding-ask-are-reached-by-no-built-body.md:60-80` still says `singular_ends`' sheet arm reads the cusp as no end and no built body reaches it. sure, inspection.

**MINOR 4. `read_apart`'s comment is wrong about what it accepts.** `:23331-23334` says a `Curves` read is taken against the carrier alone and "no body asks it here", returning `false`. The arm above it, `(Clear, _) | (_, Clear) => true`, accepts `(Clear, Curves)` with no lever. That is sound (the side holds to within `A ≤ ε`, the other piece is past the band), but it is not what the comment says. likely, inspection.

**NOTE 5. Claim 4 holds where tested.** `ends_at` returning both ends, or the ends swapped, makes the needle's cap `Refused(Budget)`, never certified. Dropping `(high || low)` survives every row: no fixture has neither end. Extents wider than the face, or stopping within the band of an apex, are by inspection only. sure, demonstrated for the two.

**NOTE 6. Claim 5 holds where tested.** On a cylinder rectangle at `v` tops 1, 1e3, 1e6, with the extent ending 0 to 64 ulps inside the cell, the PR changes only corner cells at 1 to 16 ulps from `Local` to `Vacuous`, exactly where a mid-edge cell was already `Vacuous`. Slivers within the touch, both ends in one cell, and three periodic-`u` extents are unchanged. The concession is `few_ulps` of the parameter, so at 1e3 it drops up to 1.7e-12 m and at 1e6 1.75e-9 m, more than ε; that predates the PR, which extends it to corners. sure, demonstrated.

**NOTE 7. Claim 6: the panic is warranted.** With it bypassed, the needle's cap turned 0.01 about the axis, which meets the sheet along another meridian, reads `Embedded`; so does the cap moved 1e4 ε in its plane. Leaned into the sheet: 0.01 `Crosses`, 1e-4 and 1e-6 `Refused(Budget)`, 1e-8 `Embedded`. So the new reading's must-refuse evidence is all at `sign_on`; no body row can carry it. sure, demonstrated.

**NOTE 8. Claim 3, what is conceded.** `s·ψ∘Φ ≥ −max|A|` exactly, so the crossing conceded is ≤ ε whatever ρ is. But `A` is decided over the cell, not as DESIGN's depth `θ²/2κ`: a plane leaned θ passes in any cell shorter than ε/θ and is levered at the pair's extent. The neighbouring cells then need `Clear` by value, which is what stops the walk. Whether that is "read at the order of contact" is a reading of the rule. `rate` and curvature are not mixed: the three production sites match on the variant. unsure, inspection plus the runs above.

**NOTE 9.** `rise.lo() > 0.0` (`:21832-21833`): replacing it with `|rise|` survives everything. With the clamp κ is 0 and never levers, so the guard only decides whether a `Curves` exists for `(Clear, Curves)`. likely, demonstrated.

**NOTE 10.** The carrier arm's `read` (`side_on(.., false)`, `:3931`) does not divide by `|n|`, where `curves` does. Under a normal scaled 1e-3 a plane 100ε off read as on. Unit frame normals keep it out of reach; predates the PR. sure, demonstrated.

## Ratings
- **Idiom and structure: 4.** The reading is small and sits on the existing `Departs`/lever shape; the chart is re-spelled by hand.
- **Test quality: 3.** The positive and `A`, turn, apex rows bite; three conditions and one stated red do not, and nothing negative is above `sign_on`.
- **Honesty of docs and comments: 4.** Body, module docs and new rows matched what I measured, but for MINOR 1 to 4.

## Style
- **S1 (Q1), marked.** `signed` (`:25938`, test-only) is a hand copy of `first_order`'s filter (`:22829-22833`); the PR added the `Curves` arm to each. A third levering site would be found the same way. sure.
- **S2 (Q1/Q7), marked.** `BesideApex` re-derives the spindle chart (`û`, `û′`, `ρ″`) in topo, beside geom's jets. Only the one positive row holds the two conventions together. likely.
- **S3 (Q2).** `of`'s `hi ≤ apex.hi()` rests on where a collapsed side is placed, which nothing ties to it: my first probe placed it one ulp further out, as the row's own `to()` helper suggests, and got no `Curves` at all. The doc's "ρ > 0 everywhere off the vertex" is also short by the enclosure's width on a non-horn. likely.
- **S4 (Q7).** The span `match` could be the cell's span alone, per MINOR 1. unsure.
- **S5 (Q3).** `a_sheet_past_half_a_turn…` accepts any `Refused(_)`, so an unrelated refusal keeps it green; it picks profiles by `skip(1).step_by(2)`. likely.
- **S6 (Q6).** "Measured once on the whole walk" (the row's 2026-12-23 entry, and the body) has nothing that goes red. It cannot have a body row (NOTE 7), but the reason sits in the door's doc and not at the claim. unsure.
- **S7 (Q2).** `BesideApex`'s doc is about as long as its code. unsure.

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7, Q8. Q5 only for `by_kind`'s and `singular_ends`' docs.

## Not checked
- No base build, so "nothing else changes" rests on the 960 passes and the census, not an A/B of verdicts. An apple 1e-6 short of a horn refuses at ε 1e-12; I do not know what it read before.
- Two apexes within the band: the fixture refuses such a sheet, so I could not pose one.
- Mutants on `on_sheet`, `beside_one`, the `A` check and the two reads were run on the unit rows only (all red there).
- Reach probe: cylinder only, no sphere, cone or spline chart.
- The football set at three ε, clippy, the gate scripts, PR 10025's merge.
- I saw nothing of the other reviewer's work.

Scratch (probes, logs) is under my session scratchpad as scratch; the tree is back at the head.
