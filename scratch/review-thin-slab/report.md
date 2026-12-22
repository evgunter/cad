THIN SLAB REVIEW

PR 9814 at frozen head `89502f537a`. Probe branch `embed/thin-slab-review-a6831b` (pushed, 2 commits: probes, env-gated mutants, my own oracle, logs under `scratch/review-thin-slab/`).

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. No re-pinned verdict hides a kernel defect that I could find; every one checks against exact arithmetic on the stored coordinates. The fixes are to what the row and its text claim, and to one pin that does not pin what it says. Conditional on hosted green, which I did not read.

T = `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`.

## Claims

1. **HELD.** Closed form at lean 0.9ε, done by hand and then on the stored f64 vertices in exact rationals (my script, hull of each face's four vertices, both triangulations). As built, six cap-and-wall pairs and the caps stand at `d = K·ε` exactly (`==` in rationals): `3v1`,`5v1` against each cap, `4v1`/`1v1`, `6v1`/`2v1`. Two stand at `+4.042e-3`: `1v1`/`6v1`, `2v1`/`4v1`. `d/(K·ε) − 1` for `3v1`'s far edge against `1v1`, f64, default ε, same for all three `f`:
   | pose | mine | kernel |
   |---|---|---|
   | as built | 0 | Embedded |
   | a hundred units out | −6.28e-7 | Sliver |
   | non-dyadic | +5.03e-9 | Embedded |
   | turned (the moved body the row asks) | −8.68e-9 | BandGap |
   | turned (extruded in the frame, not asked by the row) | −2.0e-17 to +2.1e-18 | BandGap |
   | mirrored | −9.25e-9 | BandGap |
   At `Interval` each non-as-built body's coordinate enclosures (1.8e-15 to 2.8e-14 wide) are wider than its midpoint's distance from the edge, so `BandGap` is honest.
2. **PARTLY FALSIFIED** (MINOR 3). The text says "more than". The kernel's comparison is `>=`.
3. **HELD, with notes.** Off the edge nothing but `Embedded` passes; `Crosses` is excluded at every height. Any other refusal kind on the two pairs passes at `h = 1`, a budget stop included: T:397 itself asserts `Pairs 1v1/2v1` is admitted. At the default ε the list pins the kind. Two pairs and not seven because the door reports the first refusal in its walk order: `1v1/3v1`, else `1v1/2v1`. That is tight, and it will go red if the report order changes.
4. **HELD.** Each re-pinned refusal names `1v1/3v1`, and on each refused f64 body the stored distance is under the band (table). No `Clear` under the band, no `InBand` at or past it, on the poses that moved.
5. **Distance HELD (`√100.81/10 = 1.004042`). "Nothing else is" and the cause FALSIFIED** (MINOR 1).
6. **Subject kept; cover narrowed** (MINOR 4). With the whole-face arm off the as-built slab is red, so the row still pins what PR 9513 built.
7. **HELD.** Reproduced at `Interval`: `(1.002, 1.01)` and `(1.5, 1.1)` extruded in the turned frame stop at the finish, `OrientationUndecided`, volume enclosure `[-4.28e-14, 4.32e-14]`, as filed. The `h = 1` ones stop earlier, `extrusion_normal_component`, enclosure `[9.99999999999997e-9, 1.000000000000003e-8]`. Typed, and it refuses a valid body: completeness, not soundness.
8. Table below. One mutant of mine passes green (MINOR 2).
9. Answered below (NOTE 3).

## Findings

**MINOR 1 — the loose pin names a cause the tree does not bear out. DEMONSTRATED. Class: doc or claim, and an unfiled kernel gap.**
T:372–378 says the two pairs refuse because "nothing certifies where a moved body's trim lies", and cites `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`. Each pair asked alone, `h = 1`:
| body | moved? | `1v1/6v1`, `2v1/4v1` |
|---|---|---|
| as built, a hundred units out, non-dyadic (both scalars) | no | Embedded |
| **extruded in the turned frame, f64** | **no** | **refuse**: BandGap `(9.999999999999994e-9, 1.0040418e-8)`; `RunCuts` at `f = 1.1` |
| turned by `moved_by`, f64 | yes | refuse, BandGap |
| turned by `moved_by`, `Interval`, `f = 1.002` | yes | `1v1/6v1` **Embedded**; `2v1/4v1` BandGap |
| mirrored (the pinned ones) | yes | refuse |
So an unmoved body refuses the same pairs with the same bracket, and one moved body clears one. What the refusals follow is a generic orientation, not the move. I did not trace the true cause. Three consequences:
- The docstring and the tracker row's "One loose bound" section state a cause that was measured on other heads for the mirrored body only (`memories/review-and-dependency-policy.md`: never enshrine a causal story you have not checked).
- The turned slabs carry the same loose pairs, unpinned, hidden behind `1v1/3v1`.
- A part 0.4% past the band on an in-place extrusion in a turned frame is refused, and no row covers it: the cited row is about moved bodies.
Also: the PR body says the cited row "lands with PR 9718". It is on main already (commit `37c88afcbd`, PR 9642).

**MINOR 2 — `the_loose_pairs` cannot tell a loose pair from one at the band. DEMONSTRATED. Class: test gap.**
My mutant asks the pin of `1v1/5v1` and `2v1/6v1`, which stand at the band and are not loose: all three tests green. The pin asserts only "refuses, naming the pair" (T:385). It reads neither the bracket's high end (`1.0040e-8`, past the band) nor the kind. It admits `Pairs`, the very stop the row was written to catch on an end face. At `Interval`, opt 0, `(1.1, 1.0)` mirrored `1v1/6v1` read `RunCuts`, a budget stop, and counts as "a loose bound refuses".

**MINOR 3 — the row requires `Embedded` at exactly the band; the PR says the design asks for a refusal there. DEMONSTRATED. Class: contract.**
- `past_the_band` decides through `sign_within`: `magnitude >= band.escalate` (`crates/geom-core/src/predicate.rs:4024`), `lo >= band.escalate()` at `Interval` (`interval.rs:1512`). `Band::escalate`'s doc says `|m| ≥ escalate`.
- As built at `h = 1` the stored distance equals the band exactly on seven pairs, the kernel reads `Clear` (the carrier floor), and T:326–331 hard-pins `Embedded` at every ε row.
- My mutant makes the part ask strict (`d == escalate` is not past): both rows red, `(1.002, 1.0) as built: BandGap 1v1/3v1`.
So the PR body's "`[topology.tiers]` asks for more than the band there. So a refusal is allowed" describes the generic poses, where rounding lands under the edge. At the edge itself the row forbids the refusal the sentence reads out of the clause. DESIGN is itself two ways about the point: `[verdicts]` says "above K·ε" and, lines later, "decided at least K·ε apart"; `[topology.tiers]` says "more than". Not this PR's making, but the row now leans on the reading the kernel does not implement. Worth one line in the row, or a question to Ev.

**MINOR 4 — the turned pose is now the moved body's path wherever it matters. Partly DEMONSTRATED. Class: test cover, doc.**
- Before: f64 extruded in the turned frame; `Interval` reached nothing. Now: `Interval` always turns the finished slab; f64 does so at `h = 1`.
- At f64, default ε, all three on-edge slabs do extrude in the turned frame (my probe) and read the same word with the same bracket. The module doc (T:15–18) says the substitution is made "where the doors do not decide it"; at this ε they decide it, and T:245 substitutes at every ε. I did not run 1e-6; the author reports the door's refusal at 1e-12.
- A moved body is not read by the same path: its certificates are carried, and by the placement row its trims fall back to the band. So on the edge "turned" now tests what "mirrored" tests. No on-edge turned extrusion is asked at any scalar.

**MINOR 5 — the rest ask, when it lands, meets these pins. BY-INSPECTION. Class: contract.**
`[topology.tiers]`: an unshared edge that meets what two faces share and never leaves the band of the other face refuses. At `h = 1` each wall's side edge runs from the cap to exactly `K·ε` above it, never more. At `h = 1.01` its rest is `0.1ε` long. The rest ask is dead code today (`part_distance.rs:13–21`, `head_level` unread), and `the-rest-of-an-edge-…` is dispatched with a design fork on exactly this point. T hard-pins `Embedded` for all five slabs as built. Neither the PR nor the row says so. I could not tell what `split` returns on these edges; I did not run it.

**NOTE 1 — at 1e-6 and 1e-12 only the loose pin catches the part ask.** With the ask off, both rows are red at those ε only at `(1.002, 1.0) 1v1/6v1 … reads Embedded` (T:384–386). `hold` passes. Once the bound tightens and the pin is re-pinned `Embedded`, as its docstring instructs, those ε rows pass with no part ask at all.

**NOTE 2 — figures in the tracker row I could not reproduce to the digit.** Mirrored: the row says −6.1e-9, mine −9.25e-9. Turned: the row's "−2.6e-17 to 6e-18" matches the body extruded in the frame, not the moved body the row asks (−8.68e-9). Sign and conclusion agree; T:57–58's own wording ("within 1e-8·Kε") is right.

**NOTE 3 — cost (claim 9).** Alone, opt 1, 4 vCPU: f64 31 s, `Interval` 46 s; both at once 35 s. With the part ask off, 7 s. Of the f64 row's 26.6 s in part asks: 2.4 s is the `1v1/3v1` ask whose refusal the row reads, 22.4 s is the door asking the other pairs of a body it has already refused, 1.8 s the six loose asks. `Interval`: 3.8 s, 28.0 s, 2.8 s. So about 70% of each row buys nothing the row reads. That is the door's behaviour (it does not stop at the first refused pair, and reports the first), not the row's. The nextest comment's "most of the cost" is right; its 24 s and 34 s are local, two at once.

## Mutants (opt 1, default ε unless said; rows named `f64`, `Interval`, `admit` = `a_refusal_is_admitted_only_at_the_bands_edge`)

| mutant | red |
|---|---|
| author: part ask off | `f64`, `Interval`, at the list (f64 reads `BracketBudget 1v1/2v1`, `Pairs 1v1/2v1`) |
| the same at 1e-6, and at 1e-12 | `f64`, `Interval`, at the loose pin only |
| author: `1v1/3v1` read at half | `f64`, `Interval`: `(1.002, 1.0) as built: Sliver 1v1/3v1` |
| author: admission widened | `admit` only: `BandGap 1v1/3v1 at h = 1.01`. Both rows green |
| mine: part ask strict at the band | `f64`, `Interval`: as built `BandGap 1v1/3v1` |
| mine: whole-face arm off | `f64` `Pairs 1v1/6v1`, `Interval` `Pairs 1v1/5v1`, as built |
| mine: factor 2 made 1 | `f64` `Pairs 1v1/6v1`, `Interval` `Pairs 3v1/6v1`, as built |
| mine: loose pin asked of at-band pairs | **none** |
| mine: loose pin asked of a clear pair (`3v1/5v1`) | `f64`, `Interval`: reads `Embedded` |
| mine: a pose dropped | `f64`, `Interval`: 24 against 25 |

## Style

Exercised: Q1 (prose and constants greps over the touched test and `crates/sweep/tests`), Q2, Q3, Q4 (who cites the row), Q5, Q6, Q7, Q8 (T read whole).

- **T:119–159 with T:310–315, T:385** (Q7, sure). `word` is an exhaustive typed match that produces a string; the admission and the loose pin then parse that string with `ends_with(" 1v1/3v1")` and `starts_with("Crosses")`. The types are thrown away one function before they are needed.
- **T:298–301 against T:400** (Q1, sure). The edge is spelled twice: two ulps of `K·ε`, and `h == 1.0`. `SLABS` holds only an exact 1.0, so the two-ulp width is a knob nothing varies.
- **T:380–388** (Q3, sure). A pin on a known-loose bound that passes for any refusal. See MINOR 2.
- **T:203** (Q7, likely). The loose pairs are found by key name (`"6v1"`), which is the extrude door's construction order, not by the geometry that makes them loose.
- **T:211, T:245** (Q7, unsure). One boolean macro argument changes what "turned" builds per scalar. The two rows read alike and test different doors.
- **T:15–18** (Q5, sure). "Where the doors do not decide it" overstates; see MINOR 4.
- **T:39** (Q1, likely; pre-existing). `MAX_CELL_PAIRS = 65_536` is restated in three sweep test files with a comment naming `editor_core`'s constant: kept in step by prose.
- **`work/embedcorner/log.md` new entry, "No refusal names an end face"** (Q4, likely). True of the whole-body verdicts. The same PR adds a pin that requires a refusal naming end faces `6v1` and `4v1`. Main's doc said "never a refusal naming an end face"; that sentence's premise changed and its citers were not swept. I would look at the two `work/embedcorner` rows that cite T.
- **`crates/topo/src/injective.rs:9785–9789`** (Q4, sure, no defect). The kernel comment citing this row as the guard of the factor 2 still holds: my two mutants there go red.
- **`.config/nextest.toml` 24 s / 34 s** (Q6, likely). Local figures beside hosted ones, with no hosted reading yet.
- **Tracker row, "Repaired" section** (Q2, likely). It carries a table of distances as the reason each verdict is right; two of its figures are not the asked body's (NOTE 2).

## Spec deviations

- Mine: the brief's mutant "comparison made non-strict" is the kernel as it stands, so I ran the opposite (strict). I ran the unmutated rows once at 1e-6 and 1e-12 as controls for the mutants there (green, 47 s and 41 s). I added two mutants on the whole-face arm, for claim 6.
- Mine: kernel mutants and probes are env-gated edits on the probe branch (`THIN_MUTANT`, `THIN_TMUT`, `THIN_PROBE`), inert unset; the baseline was run on that build, green.
- Author's, reported: the rest of sweep not run; checks local. Not reported: MINOR 1's cause was measured on other heads; MINOR 5.

## Rubric

- Idiom and structure: 3. Exhaustive `word` is a real gain; the strings it feeds undo part of it.
- Test quality: 3. The default-ε lists and the as-built pins bite on every kernel mutant; the loose pin and the other ε rows are thin.
- Doc and comment honesty: 3. Closed form and distances are right to the digit; one cause is asserted unchecked and one sentence overstates.

## Executed, as against read

- Executed: two probe tests of my own (30 bodies at f64 and 25 at `Interval`, every face pair of the on-edge ones asked alone, 300 and 250 asks, opt 0); my exact-rational oracle over the f64 vertices and the `Interval` midpoints; the three tests at opt 1 unmutated at three ε; thirteen mutant runs; two timed runs with per-ask timing.
- Read only: DESIGN `[topology.tiers]`, `[verdicts]`, `[tolerance.measure]`; `part_distance.rs` `ask`, `read_to_face`, `past_the_band`; `sign_within` at f64 and `Interval`; the two tracker rows; main's T; the PR body (no comments on the PR). Hosted CI not read.
- Wall-clock: about 1 h 20 min, most of it builds (the sweep test binary at opt 1 took 12 min).
