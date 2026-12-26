## Verdict: NOT-MERGEABLE-AS-IS

The nonlinear core (enclosures, joining of pieces, uniqueness) held up against everything I tried. Three things around it did not:
- The linear elimination can return `Ok` with an answer that is plainly wrong.
- A debug assertion panics on ordinary boxes of values.
- `Stopped` can name only an equation that has nothing to do with the stop.

Repros are in `/tmp/claude-0/s/352573490577/scratchpad/rev-X/probe/src/bin/`: `fixed.rs`, `more.rs`, `rand.rs`, `gj.rs`, `deriv.rs`. File paths below are under `crates/geom-core/src/` unless they say otherwise.

## Findings

**MAJOR 1. A small but nonzero linear pivot gives a garbage `Ok`.** `homotopy/form.rs:400-420`, evaluated at `way.rs:719-748` and `way.rs:670`. DEMONSTRATED (`more`: T, T2, T3, T4; `fixed`: P), sure.
- `x+3y=v0`, `0.1x+0.3y=v1`, witness (1,1) at (4, 0.4), followed to (8, 0.8), answers `Ok [16.0, 0.0]`. That misses the first equation by 8. The box is x∈[0,32].
- The author means one relation said twice. In exact rationals the `f64` constants 0.1 and 0.3 are not in the ratio 1:3, so it is not `Repeats`. The pivot is about 1e-17.
- `x+y=v0`, `x+(1+1e-15)y=v1` answers `[1.0, 2.5]` where x+y=3 is asked.
- At a pivot of 1e-30, x lies in a box about 6e15 wide, still `Ok`.
- At 1e-9 the answer is good to about 3e-7. The same equations with the coefficient given as a value, so left to the way, are good to 1e-15.
- An answer never says how wide its box is, and nothing refuses. The box is honest, but `unknowns()` is not a solution.

**MAJOR 2. `solve` and `over` panic where debug assertions are on.** `way.rs:741-746`. DEMONSTRATED, sure.
- The assertion re-evaluates the *stated* equations over the final box. That forgets correlations which the elimination kept, so an equation can lose its value there although the proof holds.
- `more` A5: a level line of length 5 and a point 2 above it, with the anchor slid over ±4, panics in `over`. Release answers correctly.
- `fixed` A2: `x2=√(x1−x0)`, `x1=x0+1`, box ±1.
- `fixed` A4: the same system panics in plain `solve` when followed to v=1e17.

**MAJOR 3. `Stopped` names the wrong equations.** `way.rs:698-714`, `dependence.rs:33-65`. DEMONSTRATED (`fixed` B1 to B4), sure.
- **B2:** `x=y`, `√(x²+y²)=v`, and an unrelated `z²=w`, with v going through 0. It names `[2]`, the unrelated equation. `[1]` is meant. Without the bystander (B1) it names both, though only the length loses its derivative.
- **Cause of B2:** the look ahead holds the unknowns still at the last place proved. An equation that dies because its unknowns move there is never seen. The fallback then always names the last pivot's row.
- **B3:** a flattening triangle `[0,1]` beside a regular pair with a lever of 1e-6 or less names `[2,3]`. At 1e-5 it is right. So the naming has a scale, against "No scale" at `homotopy.rs:63`.
- **B4:** two triangles that flatten at once: only one is named.

W3 turns on this field, and the refusal carries no hint of doubt.

**MINOR 4. Guards that no test notices.** DEMONSTRATED. I planted 39 faults and 17 went unnoticed (`mut.py`, `mut.txt`). I ran the module, its unit tests and the integration tests in a harness crate.
- *Proof guards:* `start[i] < z[i]` dropped (`way.rs:400`); the end's distance from the chord left out of `exit`; the quadratic term of `integral`; `reach` from one half only; `sum_up` and `product_up` not rounded outward; whole numbers past 2⁵³ taken as exact; in `over`, a value's rate taken at its middle.
- *Answers and refusals:* `derivative` losing an eliminated unknown's own motion (the code is right: I checked it by hand); `capped` always `None`; `TooWide.share` always 0; unbounded boxes let into `over`; the caller's coefficient bound; `NOTHING_LEFT` at 1e-14.
- *Cost only:* pieces never growing; ±1 pivots not preferred.
- One planted fault only widens an enclosure, and was caught.

**MINOR 5. After `over`, `unknowns()` need not lie in `enclosure()`.** `homotopy.rs:454-486`. DEMONSTRATED (`deriv`), sure.
- Solved at 1.2 and asked over [1.21, 1.22], x0 is 1.2 beside a box [1.21, 1.22]. The docs say that the answer rounds the box's numbers.
- `derivative` then mixes the old unknowns with the new box's middle values (`way.rs:812-824`).

**MINOR 6. Good edits refused with `RanOut`.** DEMONSTRATED (`rand 12 4000 link`, cases 1428 and 3944), likely. A point fixed by the cosine of its angle to a line, about 0.2° off it, uses all 2000 pieces, and an independent tracker walks through. The body discloses the kind, but this one is two equations.

**NOTE 7.** Where branches come within 1e-12 of the way's scale without meeting, it says `Stopped`. That is safe, but the variant's doc states as fact that solutions meet or end (`homotopy.rs:264-266`). DEMONSTRATED (J).

**NOTE 8.** `Singular` is said for a step that overflows (v from −1.7e308 to 1.7e308) though the Jacobian is regular. DEMONSTRATED.

**NOTE 9.** The Gauss-Jordan move can change the sign of a zero, because of the new skip at `factor == 0.0`. In 3 million matrices no value and no verdict differed, and 100,166 differed in a zero's sign only. DEMONSTRATED.

## Claims

1. **Held.** I derived each remainder term by hand (sound). Every weakened operation went red except `integral`.
2. **Held** by argument and test. Branches 1e-8 apart are followed correctly.
3. **Broken** on "only just not zero is safe" (MAJOR 1). Otherwise held: no equation is lost, and none is taken for constant wrongly.
4. **Held**, by reading.
5. **Broken** through elimination. Held for followed unknowns: relative error 2e-16 with lengths of 1e-6 beside 1e3, and 1e-9 beside 1e6.
6. **Held.** Over about 3,500 random boxes with 4 members each, no solution lay outside its box and no derivative outside its enclosure. See MINOR 5.
7. **Broken** on the equations named and on panics. The stop's *place* held in every disagreement I examined. I examined a sample.
8. **Held** by reading: the hash is only looked up, `libm` is used, and nothing is fused. Two build profiles gave the same output on `fixed`, leaving out the cases that panic. One platform only.
9. **Held.** 80 coupled unknowns to a wall take 1.8 s. The allowance cannot be nothing by its type.
10. **Held** but for NOTE 9. The home is right.
11. **Partly** (MINOR 4).
12. **The body is right that they do not fit.**
    - DESIGN `[verdicts]` asks for named predicates where a length is read against ε. This solver knows no ε, and `geom-brep`'s own Krawczyk tests are strict inclusions as well.
    - The right thing is an `[ev]` PR that rewords W2, since it changes a ratified choice.
    - But W2's second half, that a *small* margin refuses, is what MAJOR 1 lacks. Part of that sentence is a real gap.
13. **Mostly.** Building in a closure suits relations. Evaluation still needs the names in refusals to be trustworthy, and some limit on or report of the box's width. `over` also refuses a plain slide of an anchor by ±4 beside a 3-4-5 length (`fixed` A3).

**Independent comparison.** My own tracker takes 2,000 steps, forward duals and no elimination, and a finer run where the two disagreed. About 5,000 random systems that both answered (polynomials, trigonometry, quotients, roots, linkages at scales 1e-6 to 1e3) showed no real mismatch. Three were flagged, all at solutions of about 1e-17 or below, where the tracker itself is noise. Of the 19 false stops flagged, I read 8 and judged them real stops (coincident points, kinks) that the tracker stepped over. I did not check the rest.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 lightly.
- **(matters) Q5.** "With a proof" says nothing of how good the answer is. The module docs never say that the box can be arbitrarily wide. Sure.
- **(matters) Q3.** `is()` checks width only on well-conditioned sketches, so nothing goes red as conditioning degrades. Sure.
- **(matters) Q7.** `Stopped.equations` is one flat list for two different facts, lost value and dependence. `Singular` keeps sets. A reader cannot tell which was meant. Sure.
- **Q1.** `geom_core` now has two public `Witness` types, `homotopy::Witness` and the enum at the root. Two glob imports collide. Sure.
- **Q1.** `sum_up` (`way.rs:104`) sits beside `interval::add_up`, and `magnitude` (`homotopy.rs:507`) beside `Certification::mag`, `krawczyk::mag` and `ssi/section.rs:627`. Likely one class: look for other hand-rolled outward helpers. Likely.
- **Q1.** Setting up the identity before `invert` is written in both callers (`way.rs:118`, `geom-brep/src/krawczyk.rs:64`). Likely.
- **Q2.** The comments on `NOTHING_LEFT` and `TAKES_PART` argue from "about 1e-6" and "about 1e-8", which no test holds. B3 falsifies them. Sure.
- **Q6.** The W2 question is left "open" with no tracker row. Sure.
- **Q7.** The caller's closure runs inside `with_coeff_bound`, so symbolic work done there sees another bound. Unsure whether it matters.

## Ratings

- **Idiom and structure: 4.** Clear split into form, tape and way, and one statement read at every arithmetic.
- **Test quality: 3.** Good closed forms and fuzzing, but 17 of 39 faults unnoticed, and nothing near-dependent.
- **Honesty of docs and comments: 4.** The body discloses a lot. Not disclosed: accuracy lost in elimination, and how unreliable the names are beyond "thresholds".

## Departures

- **Row:** its "Done when" is met by tests that pass. "The equations involved" is met only sometimes, and the body says only that the sets are read with thresholds.
- **W2, margin:** departs, and the body says so.
- **W6:** the body states its reading of "nothing is solved again".
- **DESIGN `[sketches.solve]`, "exact elimination":** exact in form, but its answer is evaluated in rounded arithmetic. Not said.

## Ran and not run

- **Ran:** the unit's 21 homotopy tests in the harness crate (all green), the mutations, the random comparison, and hand-made cases in debug-assert and release builds.
- **Not run:** `geom-brep`'s tests, clippy, the gates, the in-tree test binary, other platforms, the timing table, and the prototype comparison.
- I saw nothing of another reviewer's. The clone is unmodified, and my build target is deleted.
