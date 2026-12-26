# Review of PR 11344 at f83347450d3047732272e2f2aa44cfe06e5786fc

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 2 MINOR, 6 NOTE.
I found no wrong certificate that this PR opens within its callers' premises. One of the three readers still leaves a rung on the record.

Rows: branch `attempts/review-ladder-sites-4`. "Undo" below means the site's ladder run without its question, planted on this head to stand in for main. I did not build main itself.

## Correctness

**MINOR 1. `insides_at` leaves the shell it passed over on the record, beside its "on a shell" answer.** `crates/topo/src/stands.rs:1051`. DEMONSTRATED by `review_a_witness_on_a_shell_leaves_no_name_of_one_in_band`, a fast row, RED at this head.
- Pose: a witness on the wall y = 0 of the second block, past the first block's wall x = 0. At a point the first gap is 5 eps; over a box it is [0.9, 1.1] eps.
- Both runs answer "on a shell" with no escalation, and both keep the mark `Named(Unread)` for the first shell. Expected: no name.
- Cause: `point_in_solid_faces` runs before `read_candidate` opens. The candidate then sees no escalation of its own and is named `Unread` (no margin) where it should be `Undecided`. The door keeps `Unread` names beside an answer on purpose (`k_stats.rs`, `read_in_turn_with`).
- Effect, by reading `drive.rs`: a leaf with that name where its witness has none is split. So it is conservative, never a wrong certificate. But a box across the band's edge at a passed-over shell does not certify, though the answer is settled.
- Main, BY-INSPECTION: it read inside the candidate, so the name was `Undecided`. It too stayed on the record.
- Reading the shell inside `read_candidate` turns the row green, and `insides_at`'s two own tests stay green (tried, not committed).
- `Tally` compares verdicts and escalations and no marks, so the PR's row cannot see this. The 796 boxes it counts as answered may include such ones.

**MINOR 2. The argument at the shared reader is not true of a vertex off the plane, and no row draws one.** `crates/topo/src/loop_side.rs:186` says a vertex left undecided "reads there the same side, or the boundary, or nothing". It can also abort. DEMONSTRATED by `review_a_ring_off_its_carrier` (a measurement, ignored).
- Pose: two vertices well inside the run, one 9.95 eps off its plane and moving by 0.1 eps, one in it.
- Box: inside, nothing open. Member at the far end: `OffPlane`, which aborts, so it refuses. Of 1,423 boxes that answered, 237 hold such a member, and the witness agrees with the box in all 237.
- **Not new**: under undo the counts are the same, 237 and 237.
- I did not reach it through an operation. A ring's vertices are held on the face by earlier readings. That is a second premise, which neither the doc nor the body states.
- `rehome`: the same pose trips the debug check `Held::check`, on a plane (799 of 3,000 boxes) and on a wall (237 of 1,423). These are panics I caught and counted as refusals. On the wall, undo has the witness agreeing in 165 of the 237, and this PR in all 237, so there the PR removes a parting that would have caught some.

## The attacks

1. **The premise.** BY-INSPECTION it is the division's, for every member. In the split, each vertex's side and each edge's crossings are read ahead of the finish, and an undecided one refuses. In the Boolean, a ring vertex at a cut is identified, or refuses in band (`paths_rung`'s doc). For `rehome` I followed this by its doc and callers, not by a proof over every reading. For `shell_side` there is a second guard: `held_in_half_spaces` reads every curved edge's middle again on the record, so an arc left undecided escalates there and one across refuses.
   DEMONSTRATED at eps = 1e-9, whole operations over boxes against members, none wrong and none refusing:

   | Drive | Poses | Answered, nothing open | Answered, open |
   |---|---|---|---|
   | split by a hole's corner (`ring_side`) | 250 | 48 | 10 |
   | split at a drum's side (`shell_side`) | 250 | 94 | 0 |
   | flush union, difference, intersection by a hole (`ring_side`; `rehome` in the intersection only) | 40 each | 8, 8, 8 | 6, 6, 5 |
   | slab beside a cavity | 40 | 16 | 0 |

   The Boolean samples are small. All of their answered boxes part from a member on verdicts. My harness builds the operands inside the box's run only, and the records first differ there, so those partings say nothing for or against the PR.
2. **Different rungs.** The rows hold this at three eps. Members that refuse alone: only MINOR 2.
3. **`insides_at`.** A new drive about a drum's side, two walls and a shell round them: 1,500 boxes, 976 answered, none differs. An empty or longer list of shells is no parting: a shell that reads clear leaves nothing. A shell that is at a limit, with no margin, was not driven.
4. **The debug assertion.** Not reached. BY-INSPECTION every vertex the splitting mints gets a verdict (`splitting/classify.rs:508`, `splitting/insert.rs:497`), and I found no mint in the join's production code. Driven on a drum with closed edges. Voids and vertexless faces were not driven through a split.
5. **At `f64`.** No answer or refusal changes, BY-INSPECTION of all three readers against the merge base. The one difference is the assertion.
6. **Faults** (planted, not committed; eps = 1e-9):

   | Fault | Row | Result |
   |---|---|---|
   | undo | run / cut in a plane / shell side / insides | red: 188 / 201 / 97 / 88 parted |
   | undecided reading and its record dropped | run / cut in a plane / shell side / insides | red: 238 / 228 / 538 / 961 wrong |
   | the same, on a curved face only | **cut in a wall** | red: **314 wrong, 115 of them certify** |
   | a point's ladder stops at a kept rung | run / cut in a plane | red: 399 / 434 refuse |
   | the ladder stops at a kept rung, at box and point | shell side / insides | red: 470 / 166 refuse |
   | one shell's inside answer flipped | insides | **green**; three `pieces` tests go red |

   So each row sees a member that refuses, the wall's half excepted: the row stops at the plane first. The three pins of an answer past a kept rung go red when it stops there.

## Notes

- **NOTE 1.** `stands.rs:1093`: a shell with no side reads `None != Some(outside)`, so "inside". It cannot happen today, since every shell passed. It would be silent.
- **NOTE 2.** The body says `InsideShell` answers "yes or no, each". A no is not on the record: the candidate is clear and leaves nothing. The code's doc has it right.
- **NOTE 3.** `a_rings_side_of_a_cut` holds two claims in one test, so a fault at both shows only the plane's.
- **NOTE 4.** `Tally` ignores marks for every site that asks through it, not only this one.
- **NOTE 5.** `path_ring_side`, the curved twin of `ring_side`, still answers past a kept rung with no question. I did not check whether the plan holds it.
- **NOTE 6.** The insides row pins no nesting by value: it compares a box with its members only.

## The body's claims

| Claim | Found |
|---|---|
| Boxes answered 2,117 / 2,131 / 2,051 / 2,176 / 796, 0 differ | reproduced exactly, the same at 1e-6 and 1.37e-12 |
| Fault counts 238, 228, 538 | reproduced exactly |
| Fault count 974 (`insides_at`) | 961 under my own fault, which need not be the lane's |
| Cylinder half not reached | reached here: 314 |
| Three pins fail under first refusal | reproduced by a planted fault, not by `any_first_mutant` |
| "a node's record holds the side and not which reading gave it" | not at `insides_at`: MINOR 1 |
| No `f64` answer or refusal changes | by inspection |
| Suites, clippy, docs gate, 85 gates | not run |

## Style

Questions used: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

- **S1 (sure).** `stands.rs:1090`: `InsideShell` is asked by `asked_bare` over a closure that reads nothing and cannot fail. The reading happened in the question before and came out through a captured `sides`, which the door's doc warns against. It is a verdict being recorded, dressed as a question.
- **S2 (sure).** `loop_side.rs:200`, `finish.rs:3036`: each turns its own answer into a `Sign` and back by hand. An `Answer` on the side's own type, as other sites have, would say it once. Probably a class: look at the other callers of `Answered::<Sign, ()>::bare`.
- **S3 (likely).** `finish.rs:3049`: an arm for a rung that answers "on" is folded into "nothing is off the plane". No rung gives it, and the arm hides that.
- **S4 (likely).** `finish.rs:3023`: the assertion sits in a catch-all arm bound as `on`, which also holds the missing case.
- **S5 (likely).** `loop_side.rs` states a premise that the caller must keep and nothing enforces. With MINOR 2 there are two such premises, one unstated.
- **S6 (unsure).** `rows.rs`: `SplitFinishRead` lives among the Boolean's rows because the Boolean's words table names one of its rows. The table's reach may be the odd part.

## Ran, and did not

Ran: `topo`'s library tests at the three sites, at three eps; the faults and drives above. Release builds were not run, so what `rehome` does past `Held::check` there is not measured.
Not run: main built for comparison, the full suites, `sweep`, `editor-core`, the corpus drives, clippy, the docs gate, `any_first_mutant`. `any-climb-pins` and `reader-door-catches` were run only with my faults in place; they named only my lines.
