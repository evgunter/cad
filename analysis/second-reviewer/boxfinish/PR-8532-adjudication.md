# PR 8532 (dual slots): the orchestrator's adjudication (UNBLINDED)

Written 2026-12-12 ~23:53Z, after both reports, before the blind coder's
result was read. The orchestrator dispatched both reviews and knows the
arm; this table is the secondary measure (protocol rule 7). ONE fix
message went to the implementer at 23:52Z.

Verdicts: R1 APPROVE-WITH-FIXES (no MAJOR); R2 NOT-MERGEABLE-AS-IS (one
MAJOR). Rubric, both: idiom 4, tests 3, docs 3.

| finding | R1 | R2 | call |
|---|---|---|---|
| census row red on the head: `copysign_kink` reads an endpoint a third time | — | M1 MAJOR, DEMONSTRATED | TAKEN (fix A1); a gate-selection row filed with it |
| `zero_everywhere` at a dual is a selection reading every slot; slot-i claim false through it | MINOR 1 (third bullet: no row; read as a formula site, "right by inspection") | m1 MINOR, DEMONSTRATED at the function | TAKEN as R2 states it: scoped in the body, filed P1 against DL5.3/DL1, not changed here (B2). Bilateral on the site, divergent on what it is |
| formula sites with no row that fails at K slots (hull, plain_constant, store dt/dp, each) | MINOR 1, DEMONSTRATED | rows pushed for hull/plain_constant/each; names store dt/dp as unlooked (class note) | TAKEN (C3) |
| `Kink::apply` settle on slot 0 survives the author's rows | note 7 says the author's rows go red under "decision applied to slot 0 only" | m2 MINOR, DEMONSTRATED (survives on First/Second/Scaled) | TAKEN (C3). The two reports disagree on whether the author's rows catch it; R2's mutant is the narrower one (a `Trv` deciding value over `Com` tangents) |
| stackup's positional read survives every row | note 10 (reader is by parameter; not mutated) | m3 MINOR, DEMONSTRATED | TAKEN (C3) |
| `Tangent` impls admit duals over duals and over `Sym` | note 11, BY-INSPECTION | m4 MINOR, DEMONSTRATED (compiles and runs) | TAKEN (D7) |
| "spec D4/D4" | MINOR 2 | m5 | TAKEN (E13) |
| stale text; PR body contradicts itself after the trim | MINOR 4 | m6 | TAKEN (E14, E16) |
| evaluator rows cover K = 4 at f64 only; fixture fed no interval tangent | MINOR 3 | m7 | TAKEN (C4); both pushed overlapping rows, deduped by the lane |
| `sqrt` forms `r + r` per slot | Style | m8 | TAKEN (D12) |
| cost claim neither guarded nor reasoned at its site | MINOR 5 | n3 | TAKEN (E17) |
| two geom-core reds are main's | — | n1 | TAKEN as a check (F) |
| the trim was made inside the merge commit | MINOR 2 mentions the merge's own line | n2 | TAKEN (E16) |
| DL2 names the old `ContentBits` impl | — | n4 | TAKEN (E15) |
| seals admit any `D` | note 11 (matches the unbounded `T` before) | n5 | NOT TAKEN (harmless; the sealed traits' impls are bounded) |
| `mono_anchors` anchors `Dual<f64>` only | — | n6 | to the request unit's row (E18) |
| n > K chunking is not in the tree; body says "expressible" | note 9 | claim 5 (refuses at five of four) | TAKEN (E16) |
| past the count has no row | note 9 | row pushed | TAKEN (C6) |
| die has 106 continuous parameters | note 14 | — | to the request unit's row (E18) |
| `feed_node` digests a failure as the constant 1 | Style | — | TAKEN (C5) |
| memo row never asserts reuse | — | Style Q3 | TAKEN (C5) |
| `constant`/`variable` beside `still`/`seeded` | Style | Style Q1 | TAKEN (D10) |
| three statements of the count; `seed` beside `seeded`; `seed_env` | Style | Style Q1, Q2/Q5 | TAKEN (D9) |
| `Seeding` stores a slot equal to its index | — | Style Q7 | TAKEN (D9) |
| `Kink` arms a scalar cannot make; `copysign` passes the tangent twice | Style (two items) | Style Q7 | TAKEN (D8) |
| `Compiled`'s name | Style | — | TAKEN (D11) |
| no alias for the four-slot type | Style | — | TAKEN (D11) |
| `Evaluation::seeding()` beside the public `deriv` | Style | — | to the request unit's row (E18) |
| 0-based index beside a count in a message | Style | — | TAKEN (E14) |
| "at least for now … not nailed shut" against DL1 | Style | — | TAKEN (E14) |
| header opens with milestone history; 203 lines | — | Style Q8 | TAKEN (E14) |
| `TangentSlot(pub usize)` answered by `Option` at `seeded` | Style, unsure | — | NOT TAKEN (one slot type across both doors; the run-time refusal was ruled before the review) |
| `min_kink`/`max_kink` near-copies | Style | — | left to the lane, a line owed |
| `tangent_digest_nodes` beside `value_digest_nodes` | Style, unsure | — | left to the lane, a line owed |

What the pair turned on, as I read it unblinded: R2's MAJOR is a red
row neither the gate nor R1 ran (R1 ran geom-core's dual and interval
tests, not the whole suite); and the two reviewers read one site
(`zero_everywhere`) differently, R1 as a formula with a missing row, R2
as a decision that breaks the unit's headline claim by construction.
