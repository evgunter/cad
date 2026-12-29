

**Verdict: APPROVE-WITH-FIXES.** I found no pair wrongly certified because of this change, and no certificate lost. The fixes are to docs and the PR body.

Head `a80bfb2a1f`, debug builds. "Off" means `FocalTrig` disabled by an environment switch in the same binary; I did not build the merge base.

## Claims

1. **Ellipse and `off`: holds (run).**
   - I derived `(1+β²−2β cos E)·e^{iν} = (1+β²)cos E − 2β + i(1−β²)sin E`, which gives the documented identity.
   - About 57,000 random cones and rows, 48 points each: half angles 1e-6 to 1.57079, both holds, β to ±(1−1e-9), both senses, spans past three turns, `level` negative, rows up to 5 off section. No point was outside `off`. The axial part agreed.
   - `off` is at most √2 loose.
   - Correction to the brief: nothing here runs at the symbolic scalar; `injective.rs` reads at `Interval`. `ChartCurve::of` already checks that `sense` is exactly ±1.

2. **Two enclosures: one quantity (run and derived).**
   - The linear arms form ψ itself. Every other arm goes through `over`, which returns the symmetric `±|Q|/d` with `D ≥ d > 0`. That holds ψ, sign included. So the meet is sound, and only the doc wording is wrong (MINOR 1).
   - Over about 285,000 random curves (on, near and far from plane, cylinder, sphere, both cone nappes and torus), at eight widths, no two certified enclosures were disjoint. None missed ψ at sampled points.
   - The least overlap was half the narrower width, so rounding of the axis's length does not part them.

3. **Mean value form: holds (run).**
   - A box that meets an axis, apex or spine gives an undecorated `±∞`, so the formed value stands alone.
   - Infinite ends give NaN, with the same result. `meet` of NaN and a value returns the value.
   - Disjoint enclosures assert in debug. The release path gives NaN, which `is_zero` rejects.

4. **Slack: holds.** Each separator is globally `|∇ψ|`-Lipschitz, so the whole step is covered.

5. **Other readers: no change found.** The tied-vertex arm takes the value through `is_zero` and `hull`. I found no reader that needs symmetry or a multiple.

6. **One ε: holds (run).** Refused:
   - 0.6 + 0.6 (same sign), 0.95 + 0.3 and 0.3 + 0.95, on either relation;
   - 0.6 ε on each of the two relations at once.

   See NOTE 3. The gap to the edge's stored carrier is not in the sum. The doc says so, and it is the same for every `Trig`.

7. **Crossing pairs: none certified past ε (run).**
   - The cone's face along the arc was put against a plane, a cylinder, another cone, a sphere and a ring torus through the shared ellipse or circle. Each was moved 0 to 100 ε, some turned, with row misses of 0.3 to 0.6 ε.
   - About 9,000 cells were signed at 1e-9, and more at 1e-6 and 1.37e-12. My oracle, the separator's distance at the cone's own points, found none past ε.

8. **Bodies (run).**
   - 48 ops: 20/50, 45/30 and 30/30 degrees, four poses, four ops. On: 32 embedded. Off: 20. The 12 freed split 5 and 7, matching the PR's table. No verdict got worse, and all 12 are also embedded at 1e-6 and 1.37e-12.
   - With `ψ`'s second enclosure off, the verdicts at 1e-9 are the same.
   - Cones at 45°, 20° and 60° cut aslant, and one union: the cut plane moved ±1.5 ε, ±20 ε and ±1e-4 was never read embedded. For the cuts, on and off agree in every verdict.

9. **Mutants (run).** All are red in the PR's rows, for the stated reason:
   - `off` dropped; each relation dropped;
   - slack without the gradient;
   - rate at the middle;
   - formed value only; mean value only;
   - form off.

   My crossing oracle went red only for `off` dropped and for the cosine relation dropped. The PR's own rows are the guard for the others.

## Findings

**MINOR 1. `psi_formed`'s doc states the thing that would make the meet unsound.** `crates/topo/src/injective.rs:14423`. Sure; by inspection, soundness run.
- It says "`ψ` or a multiple of it", while `Trig::psi` twenty lines above says "two enclosures of that one value". A true multiple could not be met with ψ.
- What it returns is ψ, or a symmetric bound of `|ψ|`. That symmetry is the premise of the meet, and it is stated nowhere at the meet.

**MINOR 2. The audit row claims more than the code does.** `docs/predicate-dimension-audit.md:940`. Sure; by inspection.
- "Each such value met with its mean value form over the cell" follows a list that includes the graph separator's Lipschitz bound. `Trig::psi` returns `None` for the graph, so that value is never met. Only `Trig`'s and `FocalTrig`'s are.

**NOTE 3. A row's own miss is spent up to twice.** `injective.rs`, `FocalTrig::of` and `psi` (17011–17075). Sure; run.
- The cosine miss moves the ellipse's axial part and is also in `off`. A row whose `off` is 0.6 ε, against an exact plane, reads up to 1.41 ε and refuses.
- This is safe, and stored rows miss by rounding. The PR's one-ε row encodes the sum, but `FocalTrig`'s doc does not mention the cost.

**NOTE 4. "A slender cone with a far apex reads as well as any" is true only of test fixtures today.** PR body. Sure; run and by inspection.
- I found no production code that makes a cone held at a circle.
- `chart_pcurve` measures the slant from `cone.apex()` whatever the hold (`crates/geom-brep/src/pcurve_cache.rs:14717`). On a circle-held cone my minted row stood `r/sin α` off its carrier. This predates the PR. `off` still held that wrong row's miss.
- The cone separator is also still built from `cone.apex()`.

**NOTE 5. The PR body leaves out ops that read `Crosses`.** Sure; run.
- It opens by calling these bodies valid, then accounts for 12 refusals and ten more unions. Of my 48, ten more (all eight differences of the 30/30 pair, and one near-coaxial difference in each other pair) answer `Crosses(Coincidence)`, with the form on or off.
- They are not this PR's. I did not establish whether the answer is right or tracked.

**NOTE 6. Cones moved off their edges are read embedded, with the form on and off alike.** Sure of the verdicts (run); likely on the cause.
- A cut cone's lower half, its wall slid sideways by 1e-4 either way with edges left in place, is `Embedded` in both modes. By my geometry one of the two directions crosses the cut plane by about 6e-5.
- These fixtures break what tier 3 holds (an edge on its face), and the likely cause is zero by membership on the shared conic's plane. No change here, but the PR's must-refuse body row moves planes only, so it does not show this.

## Style

- **Stale links after the split (Q4), sure.** `over`'s doc (14341) still says a curve's ψ is read by `Trig::psi`; it is now `psi_formed`. `Curved::psi`'s doc (14722) lists `Trig` and `WallImage`, and omits `CapImage` and `FocalTrig`. Probably a class: grep `[`Trig::psi`]`.
- **Another mean value form (Q1), likely. Matters most.** `centred`, `wall_row::held` and now `Trig::psi` each spell "value at the middle plus rate times half-span" by hand. The wall and cap images get no second enclosure, and nothing says why.
- **Comment longer than code (Q2, Q8), sure.** `FocalTrig` carries about 35 lines of argument for about 45 of code. The derivation earns it; "Which curve the face is presented on" and "The edge's carrier is a third curve" could be one statement.
- **Fixtures use one channel kind (Q3), sure.** Every focal row test uses `Channel::Free`; a minted section is `Channel::Along`. Only the `sweep` rows cover `Along`.
- **`Form::of`'s order (Q7), likely.** Cap, then focal, then row, each doc explaining what the next one refuses. That is prose holding an order the types do not.

## Ratings

- **Idiom and structure: 4.** `FocalTrig` reuses `Trig` whole and adds one bound; the repeated mean value form is the mark against.
- **Test quality: 5.** All eight of my mutants go red in the PR's rows, for the reasons stated.
- **Honesty of docs and comments: 4.** The freed counts reproduce exactly; MINOR 1, MINOR 2 and NOTE 4 are the gaps.

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8.

## Not checked

- The PR's own `sweep` rows, including the funnel at a hundred times its size; the 10/10 pair.
- The Cost table, the timings, the PR 10686 and 12045 merges, the 440 conic halves, the at-rest-gate bodies.
- A release build, clippy, the gates, and the wider `topo` and `sweep` suites. I ran the 46 focal and torus-carrier rows at three ε, all green.
- Slips of under one ε planted in a body; wide `Interval` slopes and frames.
- Runs past the edge's end, other than through the PR's row.

