# Correspondence coding: reviews A and B of one frozen PR

Same commit and merge base in both. Verdict in both: NOT-MERGEABLE-AS-IS.
"Demo" = the report says it was shown by execution. I ran nothing.

## Labelled findings (MAJOR / MINOR / NOTE)

| # | Finding | Coding | A | B | Class | Demo A | Demo B |
|---|---|---|---|---|---|---|---|
| 1 | Open edge: the joining path to a stop may dip below its layer, where the ends' paths are not checked, so a false stop is stated | BILATERAL | MAJOR (M1) | MINOR (8, 1st bullet) | code | yes, API and body | no, inspection; "no pose found" |
| 2 | Open edge: the half cells past the ends decide, giving false folds and false foot-runs-out stops | BILATERAL | MAJOR (M2) | MAJOR (1) | code | yes, API and body | yes, API only |
| 3 | Stated size, place or reason of a stop is not where growth stops (bore bound; first failing station of a flat; a later critical point) | BILATERAL | MAJOR (M3) | MAJOR (3) | code / contract-API | yes | yes |
| 4 | A flat is accepted past the size where its feet meet and cross; the chord is read at the final size only | BILATERAL | MAJOR (M4, "likely") | MAJOR (2) | code | yes, API and body | yes, API and body |
| 5 | The proof's links can be removed with no row going red | BILATERAL | MINOR (m6) | MAJOR (4) | test-gap | yes, planted faults | yes, 10 of 12 faults survive |
| 6 | The last, near-zero-thickness layer at the size asked fails, so a provable ball is `Undecided` | BILATERAL | MINOR (m5, 1st cause) | MINOR (5) | code | yes | yes |
| 7 | `StopKind::ContactsMeet` can never be returned; dead arms | BILATERAL | MINOR (m7) | MINOR (6) | code / contract-API | no | no |
| 8 | Sweep README overclaims what the "not built" refusals say | BILATERAL | MINOR (m9) | MINOR (7) | doc or claim only | no | partly |
| 9 | The crossing-cylinders row fails at about 1% of seeds; its 2nd cause is a stop enclosed too widely as the joining path bulges | UNILATERAL A | MINOR (m5, rest) | - | test-gap / code | yes | - |
| 10 | A flat's chord lower bound is -inf as it nears zero | UNILATERAL A | MINOR (m8) | - | code | yes | - |
| 11 | `turn` is the sign of a midpoint, with no refusal where zero is inside | UNILATERAL A | NOTE (N10) | - | code | no | - |
| 12 | At a wide `Interval` size, chord and fold use the upper end only | UNILATERAL A | NOTE (N11) | - | code | no | - |
| 13 | Python has one tag for "impossible" and "could not tell" | UNILATERAL A | NOTE (N12) | - | contract-API | not stated | - |
| 14 | Path above the critical size: only sizes from its top are refuted, yet the critical size is stated | UNILATERAL B | - | MINOR (8, 2nd bullet) | code / contract-API | - | no |
| 15 | An open edge that is almost a whole loop is `Undecided` at size 0 | UNILATERAL B | - | NOTE (9) | code | - | yes |
| 16 | Asked for exactly the limit, `Undecided` after 2.2 s (B: honest) | UNILATERAL B | - | NOTE (10) | code (limit) | - | yes |

## Unlabelled and style items (outside the severity counts)

- **Both:** Krawczyk's step rewritten by hand beside the shared module; public
  surface with no caller outside tests; support distance formulas in several
  copies; `Run::flat` too long, with three work budgets; unexplained constants;
  tuples as parameter lists; the open-edge row's pose hides finding 2; one
  unwrapped doc line; the green gate covers a draft whose jobs were skipped;
  some slanted poses undecided (both measured).
- **A only:** `StopKind` and `GrowthEnd` are one enum twice; three near-copies of
  a test helper; the "not built" sentence does not say that the blend exists;
  equal cylinders cut by a seam might be `Undecided` (unsure, not run); a
  chamfer refusal through the door now takes up to 16 s.
- **B only:** one argument written four times; a test of a derived `PartialEq`;
  `chain_at` doc says `None` but returns a `Result`; the flat drops the caller's
  work budget; the runs comment is not the whole test at a node; agreement is
  tested against forms in the test file and not `arms.rs`; row status stale.

## Tally (rule 6)

**Empty: 0 for A, 0 for B.** Every MAJOR of either review was also raised by the
other, so none meets (a). (b) to (d) decide nothing.

(e) From the reports alone: both are complete, with verdict, claims, style and
gate sections, on the same commit, and neither mentions an interruption. Each
says it saw no other review. A discloses one build made in its clone's own
`target/`, since deleted. The reports cannot show more on fairness (item 4).

## Counts

| | A | B |
|---|---|---|
| MAJOR as labelled | 4 | 4 |
| MINOR as labelled | 5 | 4 |
| NOTE as labelled | 3 | 2 |

- Bilateral: 8 (rows 1 to 8). MAJOR in both 3 (rows 2, 3, 4); MAJOR in one and
  MINOR in the other 2 (row 1 A higher, row 5 B higher); MINOR in both 3.
- Unilateral A: 0 MAJOR, 2 MINOR, 3 NOTE. Unilateral B: 0 MAJOR, 1 MINOR, 2 NOTE.
- Rows exceed labels where A's m5 (rows 6, 9) and B's 8 (rows 1, 14) were split.

## Close calls

- **Row 1 decides the tally.** B gives the same mechanism as A's M1: only
  `rho > 0` is asked, and the ends are cleared only in and above the layer. So B
  raised it, and rule 6 says "at any severity". But B rated it MINOR, found no
  pose and stated no false answer. Were it coded unilateral, A's M1 would meet
  (a) to (d) and the tally would be A 1, B 0. Rule 6's text does not allow that.
- **Row 6.** A saw it as a flaky row on a closed rim, B as refusals mostly on open
  edges. Both place it in the layer at exactly the size asked, and B also saw one
  closed case. Neither proved the cause. If split, each gains a unilateral MINOR.
- **Rows 9 and 14** both turn on the joining path rising above the critical size.
  A reports a wide enclosure, B a stated size not matched by what is refuted, so I
  kept them apart. If merged, one more bilateral and one fewer unilateral MINOR each.
- **Row 3** has three routes and could be three defects. Both reviews name all
  three, so it is bilateral either way.
- **Row 5.** The fault lists overlap without being the same; one gap underlies both.
