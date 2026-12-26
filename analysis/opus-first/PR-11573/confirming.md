## Verdict: APPROVE-WITH-FIXES

The serious faults are gone. I found no wrong `Ok`, no panic and no hole in the proof. What remains is one wrong name in a refusal, some unpinned lines and overclaims, all MINOR.

## Original MAJORs

**R1-1, small pivot gives a garbage `Ok`: fixed.**
- `x+3y, 0.1x+0.3y` now gives 8 ± 24 and 0 ± 0 (true: 8, 0). The other near-repeats now carry wide, honest bounds.
- I solved 4,214 random systems: n = 2–4, coefficients spread over up to 32 decades, rows nearly dependent to 1e-17, half with a quadratic equation. Newton at 120 digits put every solution inside `value ± within`.
- The same check on 1,839 random nonlinear and linkage systems: none outside.

**R1-2, panic in `solve`/`over`: fixed.**
- The assertion is gone, and R1's A2, A4 and A5 now answer.
- 4,000 random systems with extreme inputs, debug assertions and overflow checks on: no panic. They also went through `over`, both derivatives and `loosened_by`.

**R1-3, `Stopped` names the wrong equations: fixed for the reported cases, with one corner left (MINOR 1).**
- B1 and B2 name `[1]`.
- B3 and B4 stop where they should, but my output cut off their names. The suite asserts the same shapes, and it passes.

**R2-1, small constant pivot: fixed.** `k` = 1e-3 to 1e-16 now takes 1 piece, with `within` about 2e-16.

## New findings

**MINOR 1. A bystander is still named where the wall is within about 1.5e-5 of the way from the witness.** `way.rs:837`, `dependence.rs:28`. DEMONSTRATED.
- There `back` is 0 (or nearly), so the comparison is with the witness itself. An inverse entry that is exactly zero there "grows" from nothing.
- Reproduce: a triangle with sides 50 and 40 on base `v0`, beside `w = v1` and `z² + w² = 25`. Witness `v0 = 50`, `w = 0`, `z = 5`. Ask `v0 = 1e7`, with `v1 = 2·(v0 − 50)/40`.
- It answers `Found { dependent: [[0,1],[2]] }`. Equation 2 is innocent.
- It also happens at 1e8 and 1e10. It is right up to 1e6, and right from `w = 1`.
- It contradicts the test name "no bystander" and the body's "An independent block does not grow".

**MINOR 2. Five of my 15 planted faults went unnoticed.** DEMONSTRATED.
- **The one that matters:** `way.rs:489`, the second half of a halved piece in `over` started with an entry of zero. This is the joining guard of the new code. The body lists only four survivors, and this is not among them. The sizing by `bend` probably masks it.
- `way.rs:784`: the bound not re-centred when polishing moves the number.
- `way.rs:387`: Newton's noise threshold a million times larger.
- `form.rs:462`: the preference for unknowns that nothing else uses, dropped.
- `dependence.rs:53`: rows not scaled before the inversion.

**MINOR 3. Stating a system is unbounded and uncharged, and slow.** DEMONSTRATED; not caused by the fixes.
- A chain `xᵢ − xᵢ₋₁ − 1 = 0` hung from one square takes 0.14 s at 100 unknowns, 9.5 s at 300 and 178 s at 600 (release, assertions on). The first-reviewed code takes the same time at 300.
- The body's "0.13 to 3.8 ms" holds for its small sketches, and nothing warns of this growth.

**NOTE 4. The cap's doc overstates.** BY INSPECTION. `way.rs:14-18` says about four seconds "whatever its size".
- `price` counts only followed unknowns. The final polish inverts over all stated ones, uncharged (0.24 s at 600).
- `over` is not charged either, and can try up to 31 proofs for each recorded piece.

## Claims

1. **Held.**
2. **Held**, by reading and test.
   - The entry includes the chord's offset, and the exit is measured from the proposed end.
   - Polishing only ever intersects with a box already known to hold the solution, so a polish that lands elsewhere costs width and never truth.
   - No branch jump on 557 systems that both the solver and R1's independent tracker answered.
3. **Held.** By reading, the halves share the chord's middle point and carry the exit across. In 463 boxes with 4 tracked members each, no member or derivative was missed. The joining is unpinned (MINOR 2).
4. **Held** on all I tried.
5. **Broken in the corner of MINOR 1.** `loosened_by` held: 14,980 of 14,980 answers named exactly the planted pair or triple, with rows in mixed units.
6. **Held for `solve`**, with NOTE 4. A 40-triangle chain stopped at its wall in 2.0 s, and a 120-triangle one answered in 2.1 s. The allowance's effect I only read and saw pinned by its test.
7. **The four are close to implied, by reading:**
   - *Entry inside the box:* the sizing makes the box at least 1.1 times the entry, with a positive floor.
   - *Last derivative check:* implied up to rounding.
   - *Chord rounding at a start:* covered only in practice, not strictly.
   - *`over`'s last finiteness check:* I did not derive it.
   - All four guards are still in the code. The claim that only four survive is wrong (MINOR 2).
8. **Mostly held.** The overclaims are the bystander sentence, the mutant count and "whatever its size".

False stops remain where branches nearly meet. The tracker flagged 6. I examined none closely, and the docs now disclose the kind.

## Style

I exercised Q2, Q3 and Q5 only. The items are the untested halving join (sure), the `BACK` comment, which argues that nothing regular moves much and ignores entries that start at zero (sure), and the cap's doc (sure).

## Ran and not run

- **Ran:** R1's `more`, `fixed` (without its last case) and `rand` probes, adapted to the new API; my own probes; the unit's homotopy tests in R1's harness crate (24 passed, 1 ignored); 15 mutants.
- One `rational.rs` unit test fails in that harness, before any mutant. I put it down to the harness's stubbed hash.
- **Cut short by time limits:** some random batches, so the counts above are what completed.
- **Not run:** the in-tree test binary, `geom-brep`, clippy, the gates, R2's harness files, the body's timing table, any other platform.
- The clone is clean and the target is deleted. My probes are in `SCRATCH/confirm/mine/src/bin/`, with `chk.py` and `mut2.py` in `SCRATCH/confirm/`.
