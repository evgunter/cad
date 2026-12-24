# Blind coding of reviews A and B

Read: `protocol.md`, `A.md`, `B.md`, nothing else. The BILATERAL / UNILATERAL
criteria live in a dual-review protocol that `protocol.md` cites but that was
not supplied, so this coding uses the plain sense: shared = both reviews state
the same defect at the same place. Severities are each reviewer's own labels;
no finding was checked against the code. Findings bundled under one number are
split where the parts can be fixed separately. "Style" = raised only in the
style or ratings section; "unlabelled" = raised elsewhere with no severity.
D = demonstrated by the reviewer's account, I = by inspection.

## Findings table

| # | Finding | A | B | Shared |
|---|---|---|---|---|
| 1 | `bowed_across`'s closed-hull fallback lacks the `on_nappe` / `on_canonical_sheet` guard `face_extent` keeps | MINOR 1, D (stated face; reach by a body unsure) | - | A only |
| 2 | `off_carrier` is asked only when the slope is wrong-signed, so the pair's "one ε" is elsewhere tier 3's, not measured | MINOR 2, D | MINOR 2, I plus oracle | shared |
| 3 | `off_carrier` reads the stored curve, not the edge's image on the face: a second unmeasured ε | MINOR 2 | MINOR 2 (reach unsure) | shared |
| 4 | A tie's name is read when the two sides hold one common own edge, against the docs and PR body | MINOR 3, D (two-ε consequence I) | - | A only (near 5) |
| 5 | Doc says a shared edge must be `Named::Common`; code refuses only `Tie` / `Slit`, so `NoFacts` and class `None` pass the two-ended read | - | MINOR 5, D | B only (near 4; A mentions in MINOR 7 that a missing class is allowed, not as a doc defect) |
| 6 | The split on `InSmaller` in place of a refusal is exercised by no body; its stated need or behaviour is unsupported | NOTE 4, D | MINOR 3, D | shared, severity differs |
| 7 | `bows_off` has no C1 guard, unlike the second-order vertex reading | NOTE 5, I | - | A only |
| 8 | PR body misexplains the two lens rows; the code comment is right | NOTE 6, D | MINOR 6, D | shared, severity differs |
| 9 | Tie/slit check unpinned: the tie row passes without it; no two-ended row has a tie | MINOR 7, D | MINOR 4, D | shared |
| 10 | "Collapsed vertex must be shared" guard unpinned | MINOR 8, D | MINOR 4, D | shared |
| 11 | Sheet check along a periodic axis unpinned | MINOR 8, D | MINOR 4, D | shared |
| 12 | Curved (non-iso) edge refusal on a periodic axis unpinned | MINOR 8, D | MINOR 4, D | shared |
| 13 | Nappe clip changes no outcome (A adds: the cone row's "red if" comment is false) | NOTE 9, D | MINOR 4, D | shared, severity differs |
| 14 | The chord arm is dead, and would trust a chord as a chart image | NOTE 10, D that no test reaches it | - | A only |
| 15 | Embedding rung alone now answers `Embedded` where the wall runs through a moved cut (base refuses or says `Crosses`); not stated in PR body | - | MINOR 1, D | B only (partial overlap: A's MINOR 2 has rulings past the cut certifying on stated faces and leaning on tier 3, but no body, no changed verdict, no fixture caller) |
| 16 | The `two &&` hook guard survives deletion | - | MINOR 4, D | B only |
| 17 | The "a line leaves by some edge" / `!classes.is_empty()` check is caught only by older, unrelated rows | unlabelled, D | MINOR 4, D | shared (probable: matched on description, A gives no symbol) |
| 18 | "Through the cut" unit rows pin arithmetic, not a crossing body | - | NOTE 7, I | B only |
| 19 | "Three copies at most" comment sits over a bound of 8 | Style | NOTE 8, I | shared, label differs |
| 20 | Old cone row's name still cited in open tracker rows | - | NOTE 9, I | B only |
| 21 | `bowed_across` hand-writes the existing `turn_ladder` | Style, "matters most" | - | A only |
| 22 | `InSmaller(Option<Refine>)` is always `None` from one maker, `Some` from the other | Style, "matters most" | Style (ratings) | shared |
| 23 | `bows_off` carries very long prose that code should carry | Style | Style, "matters" | shared |
| 24 | "Either face may be the one that bows" omits that a plane never reads | Style | - | A only |
| 25 | `face_extent` recomputed on every `bows_off` call (B adds `named` called twice) | Style | Style | shared |
| 26 | A test matches a refusal by searching its `Debug` text | Style | - | A only |
| 27 | Second derivative of ψ spelled in parallel copies (`slope_and_bend`, `curving`, a third reader) | - | Style, "matters" | B only |
| 28 | Test setup (`across` closure, piece pairs) respelled per row | - | Style | B only |
| 29 | `bowed` returns `Certified` before the `unread_tangency`, tied-vertex and `opens_within_band` refusals run | - | Style (Q4), unsure any pair exists | B only |
| 30 | Frustum gains are absent from the PR body, and six of nine still take 53 to 104 s | unlabelled, D | - | A only |

Not coded as findings: checks that held, the base's own red rows, B's Q7
suggestion to measure always (the remedy for 2 and 15), and A's remark on the
timings table, which A says the PR discloses.

## Contradictions

No outright contradiction. Tensions:

1. **Crease guard (row 7), unresolved from the texts.** A says `bows_off` has no
   C1 guard. B lists "crease" among the mutants the PR's topo rows catch, which
   suggests some crease handling exists. B does not say what it mutated, so
   they may concern different code.
2. **Row 17, minor.** A counts two older rows catching the dropped check, B one.
   Mutants and row sets differ.
3. **Remedy, not fact.** B proposes always calling `off_carrier`. On A's account
   (and B's own finding 2) that call measures the stored curve, so it would
   leave row 3 open.

Not contradictions: A's `Off` at 1.8ε and beyond against B's "never `Off` at
1.01ε" (B's oracle and its finding 2 separately report certifying a shared
ruling 2ε off); 13 of 22 against 17 of 24 mutants (different sets); A's
two unit rows that redden against B's "reached by no row" (B also notes those
unit asserts); slow frustum cuts against B's 0.35 s census (different bodies).

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 4 |
| Test quality | 4 | 3 |
| Doc and comment honesty | 3 | 3 |
| Executed | yes: oracle, mutants, cuts, rows | yes: oracle, mutants, census, rows |

Both report no crossing pair certified on a tier-3-valid body.

## Counts

- By the reviews' own numbering: A 0 MAJOR, 5 MINOR, 5 NOTE; B 0 MAJOR,
  6 MINOR, 3 NOTE.
- Distinct findings after splitting: 30. A holds 22, B holds 22.
- Shared: 14 (rows 2, 3, 6, 8-13, 17, 19, 22, 23, 25). Same label in 9 (6 MINOR,
  3 style); label differs in 5, B the higher in each.
- A only: 8 = 2 MINOR (1, 4), 2 NOTE (7, 14), 4 style or unlabelled
  (21, 24, 26, 30).
- B only: 8 = 3 MINOR (5, 15, 16), 2 NOTE (18, 20), 3 style (27, 28, 29).
- MAJORs, shared or unilateral, demonstrated or not: 0.
- Unilateral MINORs demonstrated: A 2 of 2 (on stated faces or a unit read),
  B 3 of 3 (row 15 on a sweep body that tier 3 refuses).
- Judgement calls that would move the counts: row 15 as B only, row 17 as
  shared, rows 4 and 5 as distinct.
