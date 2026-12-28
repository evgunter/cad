# Blind coding: reviews A and B of PR 12034

Unit of coding: each review's own numbered findings, split only where one part matches the other review's separate finding (F9). `protocol.md` does not say style answers are findings, so Q1 to Q8 are not coded. Its detailed BILATERAL / UNILATERAL rule is by reference to a file outside the three read, so the matching rule used is the brief's: same defect, same place. Severities are the reviews' own.

## Findings table

| id | finding | severity in A | severity in B | class |
|---|---|---|---|---|
| F1 | The tracker row's and PR body's "No body is known to need it" is false: a boolean (`A` minus a tool whose top turns from a line to an arc) needs the arc's half and refuses. (A1, B1) | MINOR, demonstrated | MINOR, demonstrated | both |
| F2 | No row tests that one half set aside does not answer for the other half; a mutant that certifies the crossing survives (`injective.rs:53950`). (A2) | MINOR, demonstrated | — | A only |
| F3 | The README (`:888`) and `held_to_facts` (`injective.rs:26957`) still say the corner's error is held separately from the depth, which `one_depth` now sums for a cut piece. (A3, B2) | MINOR, by inspection | MINOR, by inspection | both |
| F4 | The separator list (`injective.rs:27905`, `:27910`, `:27942`) is stale about `cut_apart` calling `tangent_side` and separator 1. (A4) | MINOR, by inspection | — | A only |
| F5 | An overlapping parked tracker row in `work/embedcorner/` ("form 3") is neither updated nor mentioned. (A5) | MINOR, by inspection | — | A only |
| F6 | What a certificate concedes can exceed ε in total (up to 1.21 ε), a known per-face concession. (A6) | NOTE, demonstrated | — | A only |
| F7 | The PR body undersells its evidence: `a_box_along_an_inflection_ruling` already asserts all 108 results sound. (A7, B4) | NOTE, run reported (not labelled) | NOTE, demonstrated | both |
| F8 | Three things the change relies on have no row in the new test: the `x.face != y.face` guard, the sine across a cut half, and the moved corner. (B3) | — | MINOR, demonstrated | B only |
| F9 | A cut corner is held to a stricter allowance than an uncut one, and this is not said where a reader would look. (part of A3, B5) | MINOR (inside A3), by inspection | NOTE, by inspection | both |

Coding notes:

- **F3:** the sites overlap but are not identical. A adds README `:731` and the row at `:58196`; B adds the module doc at `injective.rs:329` and `:460`.
- **F8:** A reports the same three surviving mutants under its claims 1, 5 and 8, but raises no finding and gives no severity. Coded B only on that ground; it is an observation both reviews made.
- **F9:** the closest call. A says it in two sentences inside A3, not as its own finding. If it is not split out, B5 becomes B only.
- **Not coded:** B's remark, with no severity, that tilted boxes refuse in the boolean's classification and "may deserve its own issue".

## Contradictions

1. **Whether a certified pair can be deeper than ε.** Both report a random sweep of about 9,000 cases.
   - A (finding 6): "none of the pairs newly certified had the wall more than 1.21 ε inside the face", with the excess appearing "only when the wall, or an edge's end, is itself about ε off the vertex".
   - B (What I ran): "About 9,200 readings certified, none deeper than ε; the worst was 0.998 ε". B puts its own earlier readings over ε down to "an error in my measure and from inputs past ε".
   - The reviews' inputs and depth measures may differ, so both could be true of their own sweeps. Neither report settles it. Both agree that no wrong verdict follows.

No other point found where one review denies what the other says.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 3 |

## Counts

Distinct findings: 9.

| severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 2 (F1, F3) | 3 (F2, F4, F5) | 1 (F8) |
| NOTE | 1 (F7) | 1 (F6) | 0 |
| split: MINOR in A, NOTE in B | 1 (F9) | 0 | 0 |
| **total** | **4** | **4** | **1** |

By each review's own numbering: A has 7 findings (5 MINOR, 2 NOTE); B has 5 (3 MINOR, 2 NOTE).

Demonstrated by a run:

- **A: 4 of 7** (A1, A2, A6, A7). A labels three of them "demonstrated"; A7 has no label but reports the row passing on this head.
- **B: 3 of 5** (B1, B3, B4), all labelled.
- **Unilateral and demonstrated:** A only, F2 (MINOR) and F6 (NOTE); B only, F8 (MINOR).
