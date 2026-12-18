# Blind coding, PR 9559 (frozen head `babc3841b0`)

Coder: Fable 5.2 (subagent), 2026-12-18, 61 s, 133,420 tokens. It read `A.md`, `B.md` and rule 6 of the dual-review protocol only. A/B byte **118** (even: A = R1, B = R2), drawn 2026-12-18T02:42Z before the coding and recorded then; committed here after the coding (see the row). What follows is the coder's report in substance, condensed by the orchestrator.

| Id | Defect | A | B | Coding |
|---|---|---|---|---|
| G1 | `Reading::OffPartner` returned for tangencies on the partner | A1 MAJOR | — | UNILATERAL A |
| G2 | A rigid motion of the graze refuses fault-class `Desync` at default ε | — | B1 MAJOR | UNILATERAL B |
| G3 | Typed limits at 1e-6 not in the body | A5 NOTE | in B1 / claim 7 | BILATERAL |
| G4 | Join refusal class limit → abort, pinned green | A2 MAJOR | B2 MAJOR | BILATERAL |
| G5 | Whole-cube claim and neighbours unpinned | A3 MINOR | B5 NOTE | BILATERAL, severity diverges |
| G6 | `NodeUnisolated` conflates decided and undecided | A4 MINOR | — | UNILATERAL A |
| G7 | 1e-12 coverage-budget skip | A6 NOTE | B3 MINOR | BILATERAL, severity diverges |
| G8 | `crossing.rs:28-30` apex doc inexact | A7 NOTE | B6 NOTE | BILATERAL |
| G9 | Stale apex-only prose | — | B4 MINOR | UNILATERAL B |
| G10 | Failed seed claim names no node | — | B7 NOTE | UNILATERAL B |
| G11 | Quadric notation | A8 | — | UNILATERAL A |
| G12–G14 | Krawczyk duplicate; surface forms respelled; `march_cone_ruled` wildcard | style | style | BILATERAL |
| G15–G17 | Early-return row; "claims" wording; `tangency_in` rereads | style | — | UNILATERAL A |
| G18–G19 | Unguarded cell counts; `Unproved` merges causes | — | style | UNILATERAL B |

**Tally candidates:** A1 (G1) enters: code class, one defect, demonstrated (45 of 1,600 crossing readings and 50 touch readings `OffPartner`). B1 (G2) enters: code class, one defect, demonstrated (2 of 10 motions, both orders). G4 is bilateral, not tallied.

**Tally under (a)–(d): A-only 1, B-only 1.**

**Hard to call:** G2 against G3. A reports a moved graze refusing `SeedInNode` at 1e-6 and carrying at default ε; it never raises the fault-class refusal. The coder split them; if read as one reach defect, B1 leaves the tally. The orchestrator keeps the split: A's moved graze carried at the default ε, and the fault class is B's alone.

**Bearing on (e):** no interruption or truncation in either report; both saw no other review. Methods differ (A: a 400-pose random measure and held-box widths; B: runtime mutants and ten graze motions); A counts five carry rows and B four.
