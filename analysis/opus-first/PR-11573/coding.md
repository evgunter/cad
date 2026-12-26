# Correspondence coding, 11573 (reviewers A and B, attribution-stripped)

Read: the two reports, the protocol, and `homotopy.rs`, `homotopy/{form,way,dependence}.rs` at `review/11573`. No repro was re-run: "demonstrated" is what each report says that it executed.

## 1. Findings

"(part)" means that the report has it inside a larger finding. "unrated" means raised without a severity.

| # | Finding | A | B | Correspondence | Class | Demonstrated |
|---|---|---|---|---|---|---|
| 1 | Linear elimination takes a constant pivot of any size; the `f64` answer is poor or garbage and is still `Ok` (`form.rs:400`) | MAJOR 1 | MAJOR 1 | BILATERAL | code | A and B |
| 2 | `Stopped` names equations that have nothing to do with the stop | MAJOR 3 | MINOR 2 | BILATERAL | code | A and B |
| 3 | `debug_assert!` in `arrived` panics on ordinary inputs, in `over` and `solve` (`way.rs:741`) | MAJOR 2 | - | UNILATERAL (A) | code | A |
| 4 | Guards that no test notices (surviving mutants) | MINOR 4 | unrated (claim 11; the verdict asks for a fix) | BILATERAL | test-gap | A (17 of 39), B (10 of 35) |
| 5 | After `over`, `unknowns()` can lie outside `enclosure()`, and `derivative` mixes the two | MINOR 5 | - | UNILATERAL (A) | contract-API | A |
| 6 | A good edit that passes close to flat is refused with `RanOut` | MINOR 6 | NOTE (one apex of 1,500) | BILATERAL | code | A and B |
| 7 | `Stopped` said within about 1e-12 of a meeting; the variant's doc is then false | NOTE 7 | NOTE | BILATERAL | doc | A and B |
| 8 | `Singular` said for a regular system that overflows | NOTE 8 | MINOR 2 (part) | BILATERAL | code | A and B |
| 9 | The Gauss-Jordan move changes the sign of a zero | NOTE 9 | MINOR 4 | BILATERAL | claim | A and B |
| 10 | W2's unmet margin sentence is recorded only in the PR body, with no row or mark in the tree | style Q6 | MINOR 5 | BILATERAL | doc | neither |
| 11 | The piece cap does not hold a large call "to seconds" (25 s and 120 s measured) | - | MINOR 3 | UNILATERAL (B) | doc | B |
| 12 | `RanOut` is common before a pole-type wall | - | NOTE | UNILATERAL (B) | code | B |
| 13 | `0·(x/0)` is nothing, and solves | - | NOTE | UNILATERAL (B) | code | not stated |
| 14 | Hand-rolled helpers beside existing ones (`sum_up`, `magnitude`) | style Q1 | style Q1 | BILATERAL | code | neither |
| 15 | Threshold comments argue from figures that nothing measures | style Q2 | style Q2/Q5 | BILATERAL | doc | A in part (its case B3) |
| 16 | `is()` checks width only on well-conditioned sketches | style Q3 | - | UNILATERAL (A) | test-gap | neither |
| 17 | `Stopped.equations` is one flat list for two different facts | style Q7 | - | UNILATERAL (A) | contract-API | neither |
| 18 | Two public `Witness` types | style Q1 | - | UNILATERAL (A) | contract-API | neither |
| 19 | Identity set-up before `invert` is written in both callers | style Q1 | - | UNILATERAL (A) | code | neither |
| 20 | The caller's closure runs inside `with_coeff_bound` | style Q7 | - | UNILATERAL (A) | code | neither |
| 21 | Three eliminations, two Krawczyk operators, `Structure` beside W9's test | - | style Q1 | UNILATERAL (B) | code | neither |
| 22 | `is()` gives slack on containment | - | style Q3 | UNILATERAL (B) | test-gap | B in part (M28, caught by other tests only) |
| 23 | No tracker row for cross-platform bits, timing or `atan2`; DESIGN's "Not yet built" untouched | - | style Q6 | UNILATERAL (B) | doc | neither |
| 24 | `follow` and `over` share a loop by hand | - | style Q7 | UNILATERAL (B) | code | neither |
| 25 | Newton's `most` reads only the followed unknowns | - | style Q7 | UNILATERAL (B) | code | neither |

**The one unilateral MAJOR, row 3, against item 6:**
- 6(a) met: raised as MAJOR by A. B never mentions it, and says "No panic on any listed input".
- 6(b) met: code.
- 6(c) met: it shares no cause with another row, and counts once although A gives three repros.
- 6(d) met: A's probes panicked in builds with debug assertions. The code agrees: the assertion runs the *stated* equations over the box `held`, where the correlation between eliminated unknowns is lost, so a root's argument can reach below zero.

**Folded in, not counted apart:**
- Row 1: A's style Q5 (the docs never say that the box can be wide) and B's "the doc's 'whose numbers the `f64` answer rounds' is false here".
- Row 4: B's style Q3 on `pieces <= most` and `spent == 4`, and its remark on the body's "22 mutations". Survivors that both name: `start < z`, the chord offset in `exit`, `integral`'s quadratic term, `sum_up`/`product_up`, `TooWide.share`. Each also names survivors that the other does not, none of them rated MAJOR.

**Raised only as remarks on claims or departures, not counted:**
- A: `over` refuses an anchor slide of ±4; "exact elimination" is evaluated in rounded arithmetic.
- B: `Structure::Count` cannot name the loose numbers; no `atan2`; `over` re-proves every piece; the ezpz oracle is unused.

## 2. Counts

- Distinct findings: 25.
- **Bilateral: 10** (rows 1, 2, 4, 6, 7, 8, 9, 10, 14, 15).
- **Unilateral A: 7**: 1 MAJOR, 1 MINOR, 0 NOTE, 5 style.
- **Unilateral B: 8**: 0 MAJOR, 1 MINOR, 2 NOTE, 5 style.
- **Bilateral with differing severities: 5** (rows 2, 6, 8, 9, 10). Row 4 is not among them, since B gave it no severity.

## 3. Tally candidates and close calls

**Candidate, one:**
- **Row 3, the debug assertion's panic (A).** Unilateral, MAJOR, code, one defect, demonstrated. 6(e) is for the orchestrator. Neither report says that its review was cut short. B says that its builds went through an express build slot, and A does not mention one, so check that both were permitted the same.

**Close calls:**

1. **Row 1 is one bilateral defect, and this is the closest call.**
   - *For two defects:* the triggers differ. A's equations nearly depend on one another, so the small pivot is what cancellation leaves and no better one exists in the row. B's system is well-conditioned, and a better pivot stands in the same row. B also has a second mechanism (Newton cut at 12) and a second effect (`RanOut`).
   - *For one:* both cite `form.rs:400-409` and `way.rs:670`, and both report an honest box with a silently bad `Ok`. Both break claims 3 and 5 by it. The cause in the code is the same: `pivot` never reads the coefficient's size, and the eliminated unknown is then read through its reciprocal. Both observe the same cure: with the coefficient hidden behind a value, so that the equation is left to the way, the answer is good to 1e-15 (A at a pivot of 1e-9, B on its own system). `pivot` already has that exit (`None`).
   - *What would turn it:* a rule that a defect is one only if every fix of one report's case also fixes the other's. Choosing the largest pivot in the row cures B's case and not A's. Refusing a wide box stops A's garbage, and turns B's good edit into a refusal. Split, both halves are unilateral, MAJOR, code and demonstrated, so the tally would gain **two** (one each way).

2. **Row 2 is one bilateral defect with differing severities.**
   - Both show an innocent equation in the same field, and both blame the fallback in `dependent` that always names something at the last pivot (`k + 1 == n`).
   - A's finding is larger. Only A has the look ahead that holds the unknowns still (`way.rs:698`), the dependence on scale, and the second of two sets left out. Only B has row scaling that hides a vanishing row.
   - *What would turn it:* coding by mechanism. A's look-ahead part would then be unilateral and demonstrated, and a second candidate for A if it is held to carry the MAJOR alone. I did not split it, because A raised one MAJOR on one symptom, and 6(c) counts a defect once however it is described.

3. **Row 8 is bilateral.** B has it as one sentence and one example inside MINOR 2. It does not touch the tally.

4. **Row 6 is bilateral, and row 12 is apart from it.** In row 6 the way goes through and the edit is good. In row 12 there is a wall, and the wrong thing is only which refusal is given. A's angle case and B's flat apex might have different causes; then each is unilateral, at MINOR and NOTE. It does not touch the tally.

5. **Row 11 is doc.** The defect is the sentence "to seconds". Read as a missing bound on work it would be code. It is a MINOR either way.
