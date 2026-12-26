# Review of PR 11573 (`geom_core::homotopy`), head ff104c821 / 02fedb773c5

## Verdict: APPROVE-WITH-FIXES

I found no soundness hole. About 3,500 solved random systems agree with an independent tracker, none jumped branch, and every box held its solution and its `f64` answer. One silent poor-answer case and several unpinned guards should be fixed first.

## Findings

**MAJOR 1 — A small constant pivot gives a silently poor `f64` answer, or refuses a good edit.** `form.rs:400-409`, `way.rs:304-323`, `way.rs:670`, `homotopy.rs:454-455`. DEMONSTRATED; sure of the effect, likely on the cause.
- `pivot` takes the first ±1 coefficient, else the first unknown, whatever its size.
- Reproduce: `k·x + 2y = v₀`, `x² + y² = 4`, witness `(√3.75, 0.5)`, `v₀` moved by 0.3.
- With `k = 1e-6`: 63 pieces, `x = 1.9086` where 1.89143 is true, box width 0.035, second residual 0.065.
- With `k = 1e-9` or `1e-12`: `RanOut`. With `k = 1e-3`: box 3.9e-12 against 1.3e-15.
- The same system with the unknowns swapped, or with the coefficient hidden behind a value of 1, answers in 1 piece to 1e-15.
- Likely cause: Newton is cut at 12 iterations, the unconverged proposal is proved in a wide box of the followed unknown, and the eliminated one multiplies that by 1/k.
- The box stays honest. The doc's "whose numbers the `f64` answer rounds" is false here.
- This is the defect class that the body calls fixed and pinned. Mutant M36 (stop at the first small step) passes every test.
- The trigger is narrow: a linear row with no ±1 whose lowest-index unknown has the small constant.

**MINOR 2 — `Stopped` names an innocent equation where one gradient vanishes.** `dependence.rs:27-32, 47-48`. DEMONSTRATED; sure.
- `x₂² = 4`, `x₀² + x₁² = v` (v from 1 to −1), `3x₀ = x₁x₂` gives `equations: [1, 2]`. Only equation 1 degenerates.
- Row scaling hides a vanishing row, and `k + 1 == n` always returns "the nearest".
- For the same reason `Singular` always carries a set, even for a regular witness that failed by overflow: `x·1e-320 = 1e-320` gives `Singular [[0]]`.

**MINOR 3 — The cap bounds pieces and not time.** `way.rs:14-18` says it "holds a call on a large sketch to seconds". DEMONSTRATED; sure.
- 120 chained apexes (240 followed unknowns), release: 25 s to answer, 120 s to reach `Stopped`, at allowance ONE.
- Every try does up to 12 dense O(n³) inversions.

**MINOR 4 — The Gauss–Jordan move is not a pure move.** `gauss_jordan.rs:121` skips `factor == 0.0`. DEMONSTRATED; sure.
- Old against new on 1.2M matrices: 28,566 differ in the sign of a zero. No value differs and no refusal differs.
- The body says "it moved". `geom-brep`'s 3 Krawczyk tests pass.

**MINOR 5 — W2's unmet sentence is only in the PR body.** BY INSPECTION; sure. See claim 12.

**NOTEs**
- A regular way is called `Stopped` when it comes within about 1e-12 of the way's length of a meeting. Examples: `x² = v₀² + ε²` at ε ≤ 1e-12; `x² = v` from a witness at v ≤ 1e-16; any value ≥ 1e150 or ≤ 1e-150. The words "two solutions meet, or there is none" are then false. The place reported was right each time. Sure.
- `RanOut` before a pole-type wall is common: 30 of 300 in my circle-and-line family, 0.2 s each; ×100 allowance gives `Stopped` at the same share. The body discloses this. Sure.
- `0·(x/0)` is "nothing" and solves. The module docs cover this class. Sure.
- One apex of 1,500 gave `RanOut`, with the third side drawn within 0.1% of flat. Sure.

## Claims

1. **Held.** Remainders checked by hand. 400k random rounds per operation against exact members, edges included: nothing held where a member leaves the domain.
2. **Held.** No jump in any run, including branches 1e-10 apart. But untested: see claim 11.
3. **Partly broken.** Sets and solutions are right; a value-dependent coefficient is never taken for constant. A tiny pivot is not safe for accuracy (MAJOR 1).
4. **Held by inspection.** Not pinned: M14, M15, M16 pass.
5. **Held** on scaled geometry (triangles at 1e-6 beside 1e3: error ≤ 8e-16 of own scale). **Broken** under MAJOR 1.
6. **Held.** 674 boxes, about 20,000 members, both derivatives against closed forms and re-solves: 0 misses.
7. **Mostly held.** No panic on any listed input (allowance cannot be zero by type). Exceptions: MINOR 2 and the NOTEs.
8. **Held on one platform.** Debug and release outputs are byte-identical across six batteries. No `std` transcendental, `mul_add` or walked hash.
9. **Held**, with MINOR 3. The allowance never changed an answer.
10. **Held in value**, with MINOR 4. The home is right.
11. **Partly held.** 10 of 35 planted faults went unnoticed:
    - M4: `integral` drops ½·rate·τ².
    - M8: `start < z` dropped. The test named for it cannot fail on it.
    - M9: exit without the chord offset.
    - M14, M15, M16: outward rounding of coefficients, `sum_up`/`product_up`, misses.
    - M21: cap ×100.
    - M22: failed tries not counted.
    - M35: `TooWide`'s share.
    - M36: Newton's halving rule.
    - The body's "22 mutations … each turned a test red" does not generalise.
12. **The body is right** that it does not fit: the decision is a raw `<` (`way.rs:400`, `:880`).
    - What may bind: DESIGN `[verdicts]` and the `[one-way.places]` row on named predicates; `geom-core/README.md:65` (`Margin::at_most` and its kin for a bound).
    - `geom-brep`'s Krawczyk goes through `Certification`; this goes through raw `Bounds::ends`.
    - Whether build-or-refuse is "topology-determining" is Ev's call. It does turn on equation order, which the body admits changes bits.
    - Right thing: an `[ev]` question on W2, or *Not yet* beside W2 with a row. `Proved::spent` (`way.rs:89`) is already the margin, unexposed.
13. **Held, with reservations.** `solve`, `over` and the two derivatives cover the `f64`, interval and dual lanes; refusals carry the values reached. Reservations:
    - `Structure::Count` cannot name the loose numbers that `[sketches.fixed]` asks for.
    - Answers depend on unknown order (MAJOR 1).
    - There is no `atan2`.
    - `over` re-proves every piece on each call.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 and Q8 only lightly.

- **Q1, matters most.** `way.rs:104` `sum_up` beside `interval::add_up` (`interval.rs:472`). `homotopy.rs:507` `magnitude` beside `Certification::mag`. `tape.rs:71` `point`. Sure. Look also at `dense` and `inverse`.
- **Q1.** Three eliminations: `gauss_jordan`, `dependence.rs` (full pivoting), `form.rs`. Two Krawczyk operators (disclosed). `Structure` beside the coming W9 graph test. Likely.
- **Q3, matters most.** `is()` (`tests/homotopy.rs:44-48`) gives `within` slack on containment. M28 was caught only by other tests. Likely.
- **Q3.** `pieces <= most` and `spent == 4` pass under M21 and M22. Sure.
- **Q2/Q5.** `dependence.rs:4-14` and `way.rs:28-31` justify thresholds by figures nothing measures. Likely.
- **Q6.** No `work/` row for: cross-platform bits, the W2 sentence, the timing table, the missing `atan2`. The unit's row stays `open`, and DESIGN's "Not yet built" is untouched. Sure.
- **Q7.** `follow` and `over` share a loop by hand. Newton's `most` reads only the followed unknowns. Unsure.

## Ratings

- **Idiom and structure: 4.** Clean split into tape, form and way; the brand lifetime works; helpers duplicate existing ones.
- **Test quality: 3.** Good closed forms and wall tests; 10 of 35 faults survive, among them the joining guard and all outward rounding.
- **Honesty of docs: 4.** Limits are disclosed; "to seconds", "it moved", "each turned a test red" and "the `f64` answer rounds" overstate.

## Departures

- W2's margin sentence: the body says so; the tree does not.
- The row's "ezpz may serve as a test oracle" is unused; the body is silent.
- The Gauss–Jordan zero skip: the body is silent.

## What I ran

- **Ran, public API, release:** families apex, polynomial, circle-and-line, four-bar and elimination against my own tracker; close branches; folds and poles; panics; `over`; scale; work; refusal naming; dense rational growth.
- **Ran, in the clone:** the unit's 5 source tests and 16 suite tests (green); my edge test; 35 env-switched mutants; nine gates and `work.py lint` (green). All reverted.
- **Did not run:** the `all` binary, clippy, nextest's fast set, another platform, ezpz, the `--ignored` timing.
- **State:** the clone is clean and the target is deleted. Nothing committed or posted. I saw nothing of another reviewer.
- **Slot:** the main queue was hours long, so builds went through `with-build-slot.sh --express`. One `geom-brep` build hit its 600 s limit and was finished by a second call.

Files are in `/tmp/claude-0/s/352573490577/scratchpad/rev-X/`:
- harness-rev.rs
- harness-extra.rs
- repro-tiny-pivot.out
- repro-refusals.out
- repro-close.out
- repro-work.out
- repro-gauss-jordan.out
- mutants.txt
- mutants-key.txt
- panics.out
- brep.log
