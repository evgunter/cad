# Blind coding, PR 10468

Unit of coding: one row per distinct defect. A numbered finding that bundles several defects is split; a style remark repeating a finding of the same report is folded into it. A row is bilateral when both reports name the same defect, even with different examples or severities. "Demonstrated" = a run, mutant or measurement; otherwise by inspection.

## Findings table

| # | Finding | A severity | B severity | Side | A evidence | B evidence |
|---|---|---|---|---|---|---|
| 1 | Disc slightly narrower than its hole now spends the pair budget (old path refused at once); falsifies claim 6; undisclosed, no row filed | MAJOR (1) | MAJOR (1; Q6 in part) | bilateral | demonstrated | demonstrated |
| 2 | `Smaller` answered at every cell size, so the "an enclosure that closes" claim (`injective.rs:25150`) is false | MINOR (2) | MINOR (2; Q6 in part) | bilateral | demonstrated (further cases by inspection) | demonstrated (cause by inspection) |
| 3 | "Red if" false on `record_ties.rs:4962` and `across_rows.rs:749`: both stay green without `t.side == flip(side)` | MINOR (3) | MINOR (3) | bilateral | demonstrated | demonstrated |
| 4 | Closed tracker row and PR body disagree on where the two-arc refusals go; body's row not in the tree | MINOR (4) | MINOR (4) | bilateral | by inspection | by inspection |
| 5 | `clearance.rs:9772/9935` comments on leaning past `LEAN` are stale | STYLE (Q4) | MINOR (4; Q4) | bilateral | by inspection | by inspection |
| 6 | The concessions add, up to about 2ε | NOTE (5) | NOTE (5) | bilateral | by inspection | demonstrated |
| 7 | `!= Parted` assertions pass on `Smaller` (short extent, off-image rim) | STYLE (Q3) | STYLE (Q3) | bilateral | by inspection | demonstrated (short extent only) |
| 8 | Duplicate test harnesses around `rounds_part` | STYLE (Q1) | STYLE (Q1) | bilateral | by inspection | by inspection |
| 9 | `record_ties.rs` weakened overlapping poses from a typed refusal to "not `Embedded`" | MINOR (3) | - | A-only | by inspection | - |
| 10 | Tracker row closed while both tests it names stay red | MINOR (4) | - | A-only | by inspection | - |
| 11 | The 510 to 550 s at 1e-6 has no tracker row | MINOR (4) | - | A-only | by inspection | - |
| 12 | Valid drums of radii 1 and 1000 touching at φ = 0.3 still refuse; the row runs φ = 2 only | NOTE (6) | - | A-only | demonstrated | - |
| 13 | `coplanar_faces_touching_…` over the 0.25 s fast-set bar (unsure, loaded box) | NOTE (7) | - | A-only | demonstrated (measured) | - |
| 14 | `held_on`'s precondition is enforced only by its caller; its argument stays on `held_to_facts` | STYLE (Q2) | - | A-only | by inspection | - |
| 15 | `rim_cylinder_read` doc says "two faces of one plane"; the code does not ask it | STYLE (Q5) | - | A-only | by inspection | - |
| 16 | Split counts and trial cost live only in the PR body | STYLE (Q6) | - | A-only | by inspection | - |
| 17 | `Smaller` should say what it expects to close (taste) | STYLE (Q7) | - | A-only | by inspection | - |
| 18 | `a_rims_cylinder_reads_…` rebuilds production logic, so stays green with `run_zero` removed; its "Red if" is false | - | MINOR (3; Q1) | B-only | - | demonstrated |
| 19 | `injective.rs:429` concession list omits the rim cylinder | - | MINOR (4; Q4) | B-only | - | by inspection |
| 20 | README sentence that the rim cylinder parts them is too strong | - | MINOR (4) | B-only | - | by inspection (rests on row 2's run) |
| 21 | Rim block returns `Split` before separators 2 to 6 are asked | - | NOTE (6; Q7) | B-only | - | by inspection |
| 22 | `rim_cylinder_read` doc about as long as its code | - | STYLE (Q2) | B-only | - | by inspection |

Judgement calls:
- Row 2 is one defect by shared root and shared false claim, but the cases differ. A: vertex off the rims, wider disc with ties turned. B: other rim of two arcs of unlike radius, a valid body, unfiled. Splitting by case would make it one A-only and one B-only MINOR.
- Row 6: A adds the rim's ε and the depth; B's case comes from the shared vertex's error, taken once per face, and asks that the doc name it. Same consequence, different mechanism.
- Row 8: the overlap is `rounds_part`. A sets it against `parted_near` and adds the `Round` fixture; B sets it against two closures.
- Not counted: A's remark, made only in its structure rating, that the three-valued read is computed twice per piece pair.

## Contradictions

No outright contradiction. Two tensions to check:
1. Non-harmonic rims. A (2, by inspection, "likely"): a rim that is no harmonic form gives `Smaller` at every size while the ties hold. B (claim 2): a two-arc spline rim "refuses at once, as `Structural`", while a closed spline rim splits. Both hold only if they mean different rims or roles.
2. Ties turned the other way. A (2): a wider disc with ties turned answers `Split` at every size, not `Refuse`. B (claim 3): ties the other way "are all refused". Compatible only if B's "refused" means "not certified".

Differences that are not contradictions:
- Boss 0.99 at 1e-6: A has a `Budget` refusal at 343 s, B "not finished in 850 s". B reports load on other runs.
- A certified zero overlapping pairs in its sweep; B certified pairs overlapping by up to 1.98ε. Different samples, and both hold claim 5 good.
- Verdicts differ on the same MAJOR; A says its own drops to APPROVE-WITH-FIXES if the cost is accepted.

## Ratings

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 2 | 3 |

## Counts

- Distinct findings: 22
- Bilateral: 8 (1 MAJOR/MAJOR, 3 MINOR/MINOR, 1 STYLE/MINOR, 1 NOTE/NOTE, 2 STYLE/STYLE)
- A-only: 9 (3 MINOR, 2 NOTE, 4 STYLE)
- B-only: 5 (3 MINOR, 1 NOTE, 1 STYLE)
- MAJORs: A 1, B 1, the same one, demonstrated by both. Unilateral MAJORs: none on either side.
