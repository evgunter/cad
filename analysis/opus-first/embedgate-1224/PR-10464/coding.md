## Findings table

Dem = demonstrated (run); Insp = by inspection. "A n" / "B n" locate the source.

| # | Finding | A | B | Coding | A evidence | B evidence |
|---|---|---|---|---|---|---|
| 1 | ε conceded twice (about 2ε), not "spent once" | MAJOR | MAJOR (B 1) | bilateral | Dem | Dem |
| 2 | A pair that can never pass is asked again at every cell | MINOR | MINOR (B 3) | bilateral | Dem | Dem |
| 3 | "Asked where its cells have left the rest" can never certify; the near-vertex guard is only a shortcut and its fixture is unreachable | MINOR | MINOR (B 3) | bilateral | Insp | Dem (never certifies); Insp (guard, fixture) |
| 4 | `departure`'s separator list omits the new arm | MINOR | MINOR (B 4) | bilateral | Insp | Insp |
| 5 | Sweep file `a_notched_plate_over_a_family_ends_at_its_pairs.rs` still named for the old outcome | MINOR (in its tracker-page finding) | STYLE (Q5) | bilateral | Insp | Insp |
| 6 | Planes' own sine in `least` is held by no row | NOTE | NOTE (B 7) | bilateral | Dem | Dem |
| 7 | `wall_at_its_vertices`: argument as long as the code; "Why beside `sign_on`" is measurement history | STYLE (Q2, Q5) | STYLE (Q2) | bilateral | Insp | Insp |
| 8 | The two hook rows stay green without the guard, by their own docs | STYLE (Q3) | STYLE (Q3) | bilateral | Insp | Insp |
| 9 | Hull claim skips the end pins (edge ends up to ε off their vertices) | MINOR | - | A-only | Insp | - |
| 10 | Tracker page `the-crossing-proofs-search-runs-away…` contradicts itself | MINOR | - | A-only | Insp | - |
| 11 | Rod leg of `a_budget_refusal_names_its_two_faces…` can no longer show the ask ended | NOTE | - | A-only | Insp | - |
| 12 | Closure `straight` duplicates `line_edge` | STYLE (Q1) | - | A-only | Insp | - |
| 13 | `wall_at_its_vertices` only ever returns `At`; dead `else` in the caller | STYLE (Q7) | - | A-only | Insp | - |
| 14 | Tracker page `a-strip-middle-is-read-by-no-presentation…` describes stale pins | STYLE (Q4) | - | A-only | Insp | - |
| 15 | New body rows pass with the reading off; the PR's motivation and table are stale on this base (`FINE_SPLITS`) | - | MAJOR (B 2) | B-only | - | Dem |
| 16 | "Every pair of a polyhedron's faces across one edge is certified in its first cell" is false | - | MINOR (B 5) | B-only | - | Dem in part (split pairs); Insp (dented faces) |
| 17 | The sine at one shared end is untested | - | MINOR (B 6) | B-only | - | Dem |
| 18 | In-band-vertex mutant also reddens the parted row; table names only the touching row | - | NOTE (B 8) | B-only | - | Dem |
| 19 | A second carrier arm beside separator 1 with a different rule for the zero | - | STYLE (Q1) | B-only | - | Insp |
| 20 | Each vertex is evaluated at least twice | - | STYLE (Q7) | B-only | - | Insp |

Coding choices:
- B 3 is one finding covering two that A lists separately; it is matched to both (rows 2, 3).
- A's tracker-page finding is split: its sweep-file part is row 5, the rest row 10.
- Folded, not counted again: A's Q7 "ask once per pair" (row 2); B's Q4 (row 4); A's "no row covers it" (row 1).
- Row 4: B also names two module-doc passages (`:63`, `:2580`) that A does not.
- Row 15 is B-only as a finding, but A made a statement against it (Contradictions, 1).
- The protocol file defers the detailed coding criteria to a file outside this coder's reading, so matching is by same defect at the same place.

## Contradictions

1. **`convex_wall_rows` with the reading off, at 1e-9.** A ran the "no reading" mutant against the unit rows and `convex_wall_rows` at 1e-9 and says it "went red where the table says". B says all six `convex_wall_rows` pass with the reading off at 1e-6, 1e-9 and 1e-12, and that the table says the groove rows go red at 1e-9. Given B's account of the table, both can't be true. A does not list which rows went red.

Tensions, not strict contradictions:
- **Verdict change on slipped wedges.** B: "not a verdict regression", its bodies are `Embedded` with the reading off too. A: its 15ε wedge is refused (`Budget(Pairs)`) with the reading off. The bodies differ, and A agrees with B on steeper slopes, but B's conclusion does not hold for A's body.
- **Hull claim.** B says it holds, end offsets included. A says offsets at a shared end add up to ε·sin θ to the depth.
- **Deciding the end value `Zero` as a fix.** B reports only green rows; A also reports a red in `a_notched_plate_over_a_family_ends_at_its_verdict`. Different rows were run.
- **Cost of the repeated ask.** B: "each ask is cheap" (timings not checked). A: 193 and 176 s with the reading, 164 and 158 s without, on one row.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 3 | 3 |

Verdicts: A NOT-MERGEABLE-AS-IS; B APPROVE-WITH-FIXES.

## Counts

- Distinct findings: 20
- Bilateral: 8 (rows 1-8)
- A-only: 6 (rows 9-14): 2 MINOR, 1 NOTE, 3 STYLE
- B-only: 6 (rows 15-20): 1 MAJOR, 2 MINOR, 1 NOTE, 2 STYLE
- MAJORs: A 1, B 2. One is bilateral (row 1), one B-only (row 15), none A-only; all demonstrated.
- Without rows that are STYLE only (7, 8, 12, 13, 14, 19, 20): 13 distinct, 6 bilateral, 3 A-only, 4 B-only.
