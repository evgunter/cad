# Blind coding of the review pair, PR 10332

Instrument: rule 6 of `DUAL-REVIEW-PROTOCOL.md`. Coded from the two reports alone; no code was opened and nothing was re-run, so "demonstrated" means that the report says it executed it. A finding with a matched part and an unmatched part is counted once, as BILATERAL (partial), and its unmatched remainder is listed separately.

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |
| MAJOR / MINOR / NOTE | 0 / 6 / 6 | 1 / 6 / 6 |

## 1. Correspondence

### Bilateral: seven underlying defects

| # | Defect | A | B | Severity |
|---|---|---|---|---|
| 1 | `touch_shares` on a small arc: the arc's ends stand past the curve's side, so a kiss reads as shared material; near it, pairs refuse that answered before | M4 | **M1**, and n4 (the refusals) | **Diverges: MINOR / MAJOR** (n4 is NOTE) |
| 2 | The "sign is definite" text of the `TouchSide` audit row is false, on small circles and thin ellipses | M5 | M1, closing paragraphs | MINOR / inside a MAJOR, not rated by itself |
| 3 | `shared_interior_witness` probes an edge's plain midpoint by its tangents; an unfiled fourth residue | M1 | m1 | Same, MINOR |
| 4 | No row holds the two production call sites (`census.rs:7383`, `:15955`) | M2 | m5 rows 1 and 2, and m6 | Same, MINOR |
| 5 | `touch_shares` unheld by rows: the reverse question, and the seam edge | M3, mutants 12 and 15 | m5 rows 3 and 4 | Same, MINOR; **partial both ways** |
| 6 | "Verdicts that move" understates what `spline_crossings` loses | M6 | m4 | Same, MINOR |
| 7 | A touch's arc can be on another turn than the touch | N1 | m2 | Diverges: NOTE / MINOR |

On defect 1 the reports agree on the place, the mechanism and the wrong answer. They differ on:
- **weight**: A says "not blocking" (features of 12 to 40 µm). B says a regression, and ran the whole census to show the contact dropped;
- **the old reading**: A says it refused in the order it ran, and was wrong in the other. B says main's reading is right at every size. The coder cannot settle this.

### Remainders of partly matched findings

| Finding | Unmatched part | Class | Demonstrated |
|---|---|---|---|
| A M3 | Mutants 14 (`at_x`/`at_y` guard), 16 (edges swapped at the witness site), 17 (the ends' disagreement ignored) | test-gap | Yes |
| A M5 | `touch_shares`' "both ends answer alike" rests on the same premise | doc | No |
| B M1 | About 19.7ε to 21ε: `Escalated` returned with nothing pushed, so a finding vanishes silently. A saw refusals in this range, not that one is silent. Also B's style 3 | code | Yes |
| B M1 | `kind.rs:52-60`, "whatever the arc could straddle is asked here", is false | doc | Follows from M1's run |
| B m5 | `beside` returns the angle as it came; `crosses` without the slack `σ` | test-gap | Yes |
| B m6 | The parity row's hand-made meetings: matches A's style S6, not an A finding | test-gap | No |

## 2. Unilateral findings

| Finding | Severity | Defect | Class | Demonstrated |
|---|---|---|---|---|
| A N2 | NOTE | `MeetingKind::swapped` for a touch has no row | test-gap | Yes (mutant 5) |
| A N3 | NOTE | `Crossing`'s doc promises "out of the band, either side"; a span may end inside it | doc | No |
| A N4 | NOTE | `arc_level` picks its side by `lo + hi`; `roots` can give one place twice | code | No |
| A N5 | NOTE | The README clause omits that the answer may be undecided | doc | No |
| A N6 | NOTE | A spline and the circle it stands for part on the same chord | code | In part (the spline) |
| B m3 | MINOR | Two crossings at a thin ellipse's tip come out as one `Crossing`, so parity counts one | code | Yes |
| B n1 | NOTE | "No other suite row changed its verdict" holds (a confirmation, not a defect) | claim | Yes |
| B n2 | NOTE | Almost no suite reaches the new code | test-gap | Yes |
| B n3 | NOTE | An arc from the bisection can end at 10 to 15ε, not 20ε | claim | Yes |
| B n5 | NOTE | `spline_crossings` gives `Ok(None)` where it escalated by name | contract-API | No |
| B n6 | NOTE | No search was made for a false crossing without `σ` (a disclosure; tied to m5's `σ` mutant) | test-gap | No |

On B m3, A's claim 3 says "Held", with 1,182 crossings all true. A did not raise this shape.

### Style, in short form

| Bilateral | A | B |
|---|---|---|
| Two public `MeetingKind`s with opposite `arc`s | S1 | 2 |
| `Spot` lets a bare point through | S2 | 5 |
| `crosses`: the doc is longer than the code | S5 | 7 (partial: B adds `kind.rs`'s module doc) |
| The parity row's loop over `x` tests nothing | S6 | 9 |
| `IsoPiece::ends` kept for tests | S8 | 11 |

Unilateral A (5): S3 three spellings of "sine enough"; S4 the arc's end solved three ways; S7 `Unbuilt` overloaded; S9 `materials_meet`'s `AtEnd` arm; S10 `half_of` and `sheets_part`.

Unilateral B (11): 1 two homes for the arc's level; 3 `Escalated` unpushed; 4 `AtEnd` repeats `Hit::End`; 6 the side read at far-off places; 8 `kind_rows` assertion misses the small curve; 10 spline rows far from the threshold; 12 the 6e-3 claim not run, constants unexplained; 13 filed rows without pose or priority; 14 stale lever record; 15 eight arguments; 16 the size of `census.rs`.

## 3. Tally by rule 6

**Nothing enters. Tally: 0.** The pair has one MAJOR.

| MAJOR | (a) unilateral | (b) class | (c) dedup | (d) demonstrated | (e) fair pair | Enters |
|---|---|---|---|---|---|---|
| B M1 | **Fails**: A M4 is the same defect, as MINOR | code | One, with n4 and its doc sentences | Yes | Nothing against it in the reports | **No** |

(a) codes a finding as bilateral "at any severity", so the severity gap is recorded and does not make it unilateral. A raised no MAJOR. B m3 is unilateral, code and demonstrated, and fails (a) as a MINOR.

(e): both reports name the same frozen head and base, are complete, and say they saw no other review. A cut two of its own slow runs short, which is not an interrupted review. The briefs, and any relaxation, are not visible here: the orchestrator confirms item 4.

## 4. Counts

| | MAJOR | MINOR | NOTE | Total |
|---|---|---|---|---|
| A, bilateral | 0 | 6 | 1 | 7 of 12 |
| B, bilateral | 1 | 5 | 1 | 7 of 13 |
| **A, unilateral** | 0 | 0 | 5 | **5** |
| **B, unilateral** | 0 | 1 | 5 | **6** |

| Unilateral | Demonstrated | Not |
|---|---|---|
| A | 2 (N2; N6 in part) | 3 (N3, N4, N5) |
| B | 4 (m3, n1, n2, n3) | 2 (n5, n6) |

Bilateral underlying defects: 7, all demonstrated by both reports. Severity diverges on defects 1 and 7, and B gives 2 no rating of its own. Style: 5 bilateral, 5 unilateral A, 11 unilateral B.

## 5. Where I was unsure

- **B M1's silent `Escalated` (the one that could move the tally).** Read as its own defect, it is unilateral, code, demonstrated, and under a MAJOR heading, so it would be a candidate. I kept it in M1: B reports it as part of M1, and it shows only where the small arc's ends come back into the band, so (c) counts it with M1. B rates it by itself only as style.
- B m5 row 3 against A mutant 12: described from opposite ends; I read both as dropping the first-in-second question.
- B n2: near A M2 and M3 in effect, but A never says how seldom suites reach the code, so unilateral.
- B n3: A's claim 4 gives ends "`0.99e` to `3e` apart", which holds the same fact, but A does not raise it.
- B n4: matched to A M4's third bullet; B's own point is that the PR body omits it.
- B n5: A mentions `spline_crossings` "saying less" only as a deviation that the PR reported, so unilateral.
- A N2 against B claim 6: B says its unswapped-arc mutant is killed. That may be A's mutant 4 (`flip`), also killed, and not mutant 5.
- A N6: class could be claim instead of code.
- B style 10 against A S5's last sentence (one row holds the factor 4): near, but coded apart.
