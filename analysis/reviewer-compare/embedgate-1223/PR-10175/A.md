Review report, PR 10175

**Verdict: APPROVE-WITH-FIXES.** Head ce410eaf0e, no MAJOR. I found no wrong certificate and no new refusal of a valid body. Topo's fast set passes unmutated at default ε (5,875). Tree restored; scratch is `r10175-*` in my scratchpad.

**Why claims 1, 2 and 4 hold.** Each of the three pencils proves its own sign over the cell (`Q_sep = λQ_other + P·P′ + R` is an identity, `R` enclosed), then compares it to the kept side. So a wrong tier 3 side can only refuse. The one thing the question takes from tier 3 beyond a sign is `held_apart` (NOTE 6).

## Findings

1. **MINOR. A one-signed form is refused as `Cross`, depending on rim order.** `tied_faces.rs:628`: `middle` compares the mixed value to the first rim only, and returns it when that rim is Zero. Form `[z, −m, 1]` over a quarter turn (z half the band's zero, m twice the escalation, positive definite) reads `Cross`; the same form with rims swapped reads `Narrow`. Both refuse, but `Cross` ends as a defect ("pass through each other") and `Narrow` as a move. Claim 5's "says so truly" fails here. Sure, demonstrated.

2. **MINOR. Tier 3 passes what DESIGN says it refuses, undisclosed.** `[topology.tiers]`: "legal there only where that reading decides" and "What it cannot read, it refuses as undecided". The build keeps no fact and refuses nothing for an in-band pair, where `tied_vertex` refuses `InBand` for two edges. Only the embedding question refuses, and that is not in main's gate. No regression, but the body presents it as design and there is no *Not yet* beside the rule. Sure, by inspection.

3. **MINOR. The Zero is read on the rim's tangent ray, not on the edge.** `tied_faces.rs:552` passes `ray.dir` only; `Leaving.bend` is never read. A rim leaving within 1e-5 rad of the form's null direction and bending 1/m is 250 ε on the wrong side at 1 cm, yet reads Zero. Likewise the face can reach past a short rim's end. So "the most the wrong side could reach … over the edge as trimmed, is within ε" (PR body, module doc, `SectorRim::Zero`) is not what is measured. No certificate follows: my bent-corner scan of `vertex_pencil` certified none. Sure of the reading; likely on consequence.

4. **MINOR. PR body undercounts changed rows.** "Two rows changed what they pin", but `node_probe_rows.rs:158` now drops every `TiedFacesUnparted{Cross}` on the inside-out bicylinder, with no count or vertex pinned. Sure.

5. **MINOR. Rows that stay green without what they guard** (topo's whole fast set, default ε, demonstrated):
   - `tied_faces.rs:551`, the longer of two edges on a rim: no row has two.
   - `injective.rs:25173`, `deep(a) && deep(b)`: asking one edge passes.
   - `injective.rs:25163`, residual over the tried edge: disclosed as 1e-6 only.
   - `tied_faces.rs:382`, tangency skipped: all 4,742 unit rows pass; only three cone-apex slit rows in `topo::all` go red, incidentally.

6. **NOTE. `held_apart` is a size, taken from tier 3.** The PR's hugging walls certify at θ = 1, 3 and 10 zeros once the rim is called Decided, and refuse when it is Zero. Decided is levered at tier 3's arm, so strength matches main's old tie check. Claim 2 is true only in that sense. Sure, demonstrated.

7. **NOTE. A crease's side with an in-band slope can stand against a decided interior.** Random creased forms: 134 kept against an interior past the band, all with the crease's slope inside the band, as `CloseOrder` concedes. The question would then answer `TurnContradicted`, "never a property of the body a tolerance moves", which is untrue there. Unsure it is reachable from a body.

8. **NOTE. Dispatch correction.** PR 9909 did not touch `docs/DESIGN.md`. Its ruling is in `crates/topo/README.md` and the tracker row.

9. **NOTE. The narrowing is a design choice** against the ruling's "must refuse: a curvature inside the band", recorded as "settled by the orchestrator". The title has no `[ev]`. Likely needs Ev's word.

**What held:**
- **Claim 1:** `parting_rise` matched each surface's true height over the tangent plane on 24,000 samples, all 25 kind pairs of plane, sphere, cylinder, cone and torus, either normal: 0 misses. About 26,000 random uncreased sectors, reflex included: every kept side was the form's one sign, every `Cross` two-signed.
- **Claim 4:** 618 corner pairs × 5 reaches × both sides × both `held_apart`: no certificate on a corner straddling a crossing, none on both sides, none differing by order. Corners wholly past the ellipse certify only on the other side.
- **Claim 5:** the crescent's `Narrow` is right by inspection (ruling inside a half-turn sector, no crease).
- **Claim 6:** holds by inspection and the PR's rows.
- **Claim 7:** the link's change is mechanical; same values, same error.
- **Claim 8:** 28 of my 32 mutants went red, including turn, mirror, graft and gather (six), side order, gradient sign, corner lookup, second sector, convexity, crease end and order.

## Ratings

- **Idiom and structure: 3.** The reader is clean, but `Sector::read`/`cut`/`one_side` spread one rule over `beside`, `ends`, `inside` and `decided()`.
- **Test quality: 4.** 28 of 32 mutants caught; four premises unguarded at default ε.
- **Honesty of docs and comments: 3.** Findings 2, 3 and 4.

## Style

- **Q1 (matters most).** `tied_faces.rs:149-193` `Corner::place` is a second reader of "a direction inside a corner swept counterclockwise" beside `validate.rs:10892` and `:10942`. Likely.
- **Q1.** `injective.rs:25080` `corner_edges` repeats `one_arc_node`'s `at_v` filter. The `deep` closure is written twice (`:25003`, `:25167`). Sure.
- **Q1/Q3.** Convex→Negative is restated in the `NodeWalls::ask` fixture "as it does tier 3"; only the lens body row checks it independently. Sure.
- **Q4.** `crates/topo/tests/recourse_roster.rs:551` still lists `TIED_VERTEX_NORMAL`, which this PR deletes. Sure.
- **Q2/Q5.** `Blank`'s doc says a decided crossing outweighs it in `one_side`. A blank rim returns from `cut` before `one_side` runs, and a blank earlier in the list returns `None` first. Sure.
- **Q5.** `TiedFaces`' doc says the second stands off "in every direction of the sector". Beside a crease the wedge is not read (`:492`). Likely.
- **Q2.** `TiedFacesRefused`'s non-carriage paragraph copies `TieRefused`'s. Sure.
- **Q6.** A reflex sector beside a crease never keeps a fact, and a crease closing at order two keeps none. I found no tracker row for either. Unsure.
- **Q7.** `TiedFaces::arm()` and `sides()` have no production reader. An unparted pair is refused once per sector with identical payloads. Likely.
- **Q3.** The mirror and graft row uses the lens only, so a Zero or Decided rim is never moved. Sure.

Exercised Q1 to Q7; Q8 only around the three pencils and `tied_faces.rs`.

## Not checked

- `sweep`, `mesh`, `editor-core`, any slow row, ε 1e-6 and 1e-12.
- The crescent and the split-wall row as run.
- Spline faces, clippy and the source gates.
- A crease with a decided slope against dense sampling.
- Real bodies with a reflex or twice-met vertex; fixtures only.
- `ReadingsDisagree` beyond the PR's row and one mutant.
