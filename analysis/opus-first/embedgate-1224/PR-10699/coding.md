# Blind coding, PR 10699

Coded from A.md, B.md and protocol.md only. Both verdicts: APPROVE-WITH-FIXES.

A's finding 2 and B's finding 4 each hold two separable points, so each is split over two rows. A severity marked "part" is that of the parent finding.

## Findings table

| # | finding | claim | severity in A | severity in B | basis in A | basis in B | coding |
|---|---|---|---|---|---|---|---|
| 1 | A1 | No row holds which piece a foot tie names (`boundary_of` naming the opposite piece leaves all green) | MINOR | none; B's mutant table reports the like mutant as caught | DEMONSTRATED (mutant, oracle) | DEMONSTRATED the other way (mutant, 1 red) | A only, contested (contradiction 1) |
| 2 | A2, B1 | `leaving_end` is unguarded: wrong end and ignored `turned` leave the author's rows green | MINOR | MINOR | DEMONSTRATED (3 mutants) | DEMONSTRATED (2 mutants) | bilateral |
| 3 | A2 last bullet, B5 | The filter on ties between a face's own edges (`a != b`) has no row | MINOR (part) | NOTE | DEMONSTRATED (mutant) | DEMONSTRATED (mutant) | bilateral, severity differs |
| 4 | A3, B4 first bullet | `crates/topo/README.md:709`, `:721` do not mention the new tie | MINOR | MINOR | BY-INSPECTION | BY-INSPECTION | bilateral |
| 5 | B4 other bullets | Module and type docs are stale (`tied_vertex.rs:32`, `:498`; `clearance.rs:7074`; `injective.rs:1542`, `:24930`; `rest_facts.rs:210`) | none | MINOR (part) | - | BY-INSPECTION | B only |
| 6 | A4 | A mirrored body with a cut rim does not lift, so the mirror row compares records no question can read; not caused by the PR | NOTE | none; an aside under claim 6 bears on it | DEMONSTRATED (three planes) | - | A only (contradiction 2) |
| 7 | A5 | The own-edges filter compares raw edges, not span classes | NOTE | none | BY-INSPECTION | - | A only |
| 8 | A6, B7 | "At the first one's foot" is record order in `ties_at_feet`, lowest parameter in `PointTies::cuts` | NOTE | NOTE | BY-INSPECTION | BY-INSPECTION | bilateral |
| 9 | B2 | No row asks the question of a foot-to-foot tie, nor of an edge cut twice | none | MINOR | - | DEMONSTRATED (both cases asked, both work) | B only |
| 10 | B3 | A tie at a cut rim's own vertex is still missed; predates the PR; witness for a filed row | none | MINOR | - | DEMONSTRATED (witness body refuses) | B only |
| 11 | B6 | `tied_vertex_order` is asked of uncut edges too; a spline whose speed vanishes would lose its tie | none | NOTE | - | BY-INSPECTION | B only |
| 12 | B8 | At a slit's end, a tie of the slit's edge and another edge is not given to the slit's face | none | NOTE | - | BY-INSPECTION | B only |

Both also say the PR body's "body rows and the `swapped` mutant are what hold it" overclaims: A ties it to row 1, B to row 2. It is not counted separately.

## Contradictions

1. **Is the piece a foot tie names guarded? Direct conflict.** A: naming the opposite piece in `boundary_of` turns 0 of 21 rows red. B: "a foot's piece named on the other side" turns 1 red. A ran `across_rows` and the brought tie's rows; B does not name its row set or the row that went red, and the two mutants may sit at different places. Row 1 stands or falls on this, so it needs a rerun.
2. **Does the question read a mirrored, cut-rim body? Possible conflict.** A: such a body refuses to lift, cause not found, deserves a tracker row. B: `mirror_body` drops the chart rows, so the question must be asked only after `complete_in_place`. B's point may explain A's refusal as a harness step; A does not say whether it completed the body first.

No conflict on correctness: both found no wrong tie, a deepest certified crossing of 0.9 epsilon, and the README's paper allowance of 2 epsilon not reached.

## Ratings

| rubric | A | B |
|---|---|---|
| Idiom and structure | 3 | 3 |
| Test quality | 3 | 4 |
| Honesty of docs and comments | 4 | 4 |

## Counts

| | total | MAJOR | MINOR | NOTE |
|---|---|---|---|---|
| Bilateral | 4 | 0 | 2 (rows 2, 4) | 1 (row 8); row 3 is MINOR (part) in A, NOTE in B |
| A only | 3 | 0 | 1 (row 1, contested) | 2 (rows 6, 7) |
| B only | 5 | 0 | 3 (rows 5, 9, 10) | 2 (rows 11, 12) |
| All | 12 | 0 | | |

- Demonstrated unilateral findings: A 2 (rows 1, 6), B 2 (rows 9, 10).
- Demonstrated MAJORs from one review only: none.
- As the reports number them, before splitting: A 3 MINOR, 3 NOTE; B 4 MINOR, 4 NOTE.

## Points without severity (outside the counts)

| point | A | B |
|---|---|---|
| The `cuts` closure restates `PointTies::cuts`, kept in step by prose | yes | yes |
| `is_pieced` is a third list beside `cuts_face` and `pieced` | yes | yes |
| `ties_at_feet` is long, with many closures, and rebuilds cuts per side | yes | yes |
| `Far` duplicates `TiePoint` | yes | no |
| Two paths bring ties to a face (`FaceFacts::ties`; `boundary_of` and `recording`) | no | yes |
| `ties_across` and `ties_at_feet` repeat the pairing loop; lune test spelt two ways | no | yes |
| The lune test's "far end is not here" clause has no row (mutant table only) | yes | no |
