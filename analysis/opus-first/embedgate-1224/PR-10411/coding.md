# Blind coding, PR 10411

Bundled items are split where they name separate defects; a split part carries its parent item's severity. "style" = raised only in the report's ungraded Style section. "run" = demonstrated; "insp." = by inspection.

## Findings table

| # | Finding | Claim | A sev. | B sev. | A how | B how | Coding |
|---|---|---|---|---|---|---|---|
| 1 | Cover proof: "zero beside V" | The step in `read_visits`' argument is false when loops pair arms across sectors; the conclusion holds because the difference is never negative | MINOR (2) | MINOR (3) | insp. | run | bilateral |
| 2 | `visits_unread` Structural/Local choice unpinned | Changing which answer it gives leaves all 11 rows green; rows assert only `is_err()` | MINOR (3) | MINOR (5) | run | run | bilateral |
| 3 | Per-corner turn shift unpinned | Removing the shift in `read_visits` leaves the rows green | MINOR (3) | MINOR (5) | run | run | bilateral |
| 4 | `Among::near` first-corner branch unpinned | Using the cell's middle instead leaves the rows green | MINOR (3) | MINOR (5) | run | run | bilateral |
| 5 | Widening unpinned though a row can show it | The body says no row can tell; a row on the piece's range can | MINOR (3) | MINOR (4) | run | run | bilateral |
| 6 | Reflex doc names the wrong answer | `read_visits`' doc says a reflex visit "is `Structural`"; with an arc the cell answers `Local` | NOTE (9) | MINOR (2, second bullet) | run | run | bilateral |
| 7 | README bullet lacks *Not yet* | `crates/topo/README.md:767` states the rule whole; unread cases remain, and the reflex curved visit has no tracker row | MINOR (5; also Q6) | MINOR (6) | insp. | insp. | bilateral |
| 8 | Tracker row "It is `Structural` there" stale | The line in `a-chart-face-pinched-...` is made stale by this PR | NOTE (7) | NOTE (7) | insp. | insp. | bilateral |
| 9 | Tracker rows cite an untracked `probes/` path | `probes/small-balls-and-pinched-walls/...` is not in the tree | NOTE (8) | NOTE (7) | insp. | insp. | bilateral |
| 10 | Body's results name an earlier head | Results are for `30b0db8de09`, not the frozen head | NOTE (10) | NOTE (8) | insp. | insp. | bilateral |
| 11 | `unread_corners` / `beside_curve` docs stale | They still say such a corner is read at no depth | style (Q4, "marks most") | part of MAJOR (1); Q4 | insp. | run | bilateral |
| 12 | `stuck`'s "A plane's pieces" comment stale | It now covers cylinder sectors too | style (Q4) | style (Q5) | insp. | insp. | bilateral |
| 13 | `read_visits`' doc longer than its code | The argument outweighs the code and holds the false step(s) | style (Q2) | style (Q2) | insp. | insp. | bilateral |
| 14 | `Option<&Among>` threading | `None` at the old call sites, two `too_many_arguments` allows | style (Q7) | style (Q7) | insp. | insp. | bilateral |
| 15 | `quadrant` shadows `walls` | The parameter is shadowed partway down | style (Q7) | style (Q2) | insp. | insp. | bilateral |
| 16 | Immediate refusal now costs the budget | `visits_unread` passes on `Local` for a line running into a tangent arc; those cells were `Structural` before | MINOR (1) | - | run | - | A only |
| 17 | Grant check reads another presentation | `held_to_the_grant` rebuilds each visit alone and does not read `read_visits`' `Sectors` pieces | MINOR (4) | - | insp. plus one run | - | A only |
| 18 | Closed issue lists three bodies, row asks one | `1v3` and the other ops' `20v5` are not asked the embedding question | MINOR (6) | - | insp. | - | A only |
| 19 | 9 of 1,194 moved bodies refused together | They part visit by visit but not together | NOTE (11) | - | run | - | A only |
| 20 | A visit's corner has two spellings | `Among.corners` and the readers choose the corner from different walls | style (Q1) | - | insp. | - | A only |
| 21 | Test helpers nearly repeated | `told`/`alone`/`walls_and_vertex_1` against `parted_near`/`both_rims_and_vertex_1` | style (Q1) | - | insp. | - | A only |
| 22 | Removal table not rerun after main merged | A process gap; the table reproduces | style (Q6) | - | run (reproduced) | - | A only |
| 23 | Wide cell refuses for good what a small one certifies | `unread_corners` still calls these corners `Structural`; with both faces multi-visit, `stuck_together` returns `Refuse`, not `Split` | - | MAJOR (1) | - | run on faces; no body found | B only |
| 24 | "A reflex visit refuses" false for two lines | Two-line visits of 180 to 230 degrees are read, `Ok(3)`; doc, body and test premise are wrong | - | MINOR (2) | - | run | B only |
| 25 | Cover proof: "does not come back" | Stronger than the proof needs | - | MINOR (3) | - | insp. (parent item marked demonstrated) | B only |
| 26 | `visited_alone`'s tests unpinned | Shared-wall and `v != held` tests can go with the rows green | - | MINOR (5) | - | run | B only |
| 27 | `visits_at`'s half-checks unpinned | Either half removed alone leaves the rows green | - | MINOR (5) | - | run | B only |
| 28 | Tracker row cites `slides_within` | No source at this head has that name | - | NOTE (7) | - | insp. | B only |
| 29 | Covering argument written twice | At `sectors` and `read_visits`, by proofs that disagree on pairing | - | style (Q1) | - | insp. | B only |
| 30 | "Which corners are readable" lives in two places | The readers and `unread_corners` | - | style (Q1) | - | insp. | B only |

Judgement calls: 6 and 24 concern the same doc sentence but different errors in it (which answer, and whether it refuses at all). 11 and 23 share a place: both reports call the docs stale, only B claims a behavioural defect. Merging each pair would give 28 findings: 15 bilateral, 7 A only, 6 B only.

## Contradictions

1. **`unread_corners` / `beside_curve` (11, 23).** A: "The code is right and the text is stale", an ungraded style item. B: the code is also wrong, a MAJOR; a wide cell gets a permanent refusal. B would drop it to MINOR if no such body reaches the walk. This is the one direct contradiction about the code.
2. **Reflex doc sentence (6).** Same observation, `Local` and not `Structural`: A grades it NOTE, B includes it in a MINOR.
3. **The covering proof (1, 25).** A: one false step. B: two steps not as written. Both grade MINOR and both say the conclusion holds.
4. **Honesty rating.** A 4, B 3.
5. **Size of the `among` threading (14).** A: four functions. B: five.

Differences that are not opposites:
- Cost of refusals (16): A demonstrates a refusal going from immediate to the full budget. B saw unchanged refusals take up to about twice as long and drew nothing from it, citing machine load.
- Red rows: A met three red `boolean::` rows, also red with the reading off; B "met no red". They ran different sets.
- Unread cylinder case (7): A says "two coordinate lines", B "four coordinate lines"; possibly per visit against per face.
- Joint against separate reading: A reports 9 bodies refused together that part separately; B reports one certificate not matched by a lone visit. Opposite directions of the comparison.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 4 | 3 |

Verdict: APPROVE-WITH-FIXES in both.

## Counts

- Distinct findings: 30. Bilateral 15, A only 7, B only 8.
- By each report's own numbered items: A 0 MAJOR / 6 MINOR / 5 NOTE; B 1 MAJOR / 5 MINOR / 2 NOTE. Style items are ungraded and not in these.
- Demonstrated MAJOR raised by one report only: 1 (B, finding 23).
