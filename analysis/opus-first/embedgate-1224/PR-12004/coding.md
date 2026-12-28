# Blind coding, PR 12004: reviews A and B

Coded from protocol.md, A.md and B.md only. protocol.md takes its BILATERAL / UNILATERAL and tally criteria from `docs/DUAL-REVIEW-PROTOCOL.md`, which was not among the files; the brief's rule (same defect, same place) is used instead. protocol.md does not say style answers are findings, so none is coded. "Run" means the review says it demonstrated the finding by running something.

## Findings table

| id | finding | A | B | class | run in A | run in B |
|---|---|---|---|---|---|---|
| F1 | On a cylinder, `BoundAt::Unsaid` lets any recorded meeting at a bound name the slit's end, though the doc says it is with an edge of the rim (`ties.rs:555`, `:619`). | MINOR (1) | MINOR (3) | both | yes | yes |
| F2 | The comment that the finish still refuses across the rim by undecided sides is false, and `across_the_rim` is looser for it (`record_ties.rs:4565`, `:4596`). | MINOR (2) | MINOR (2) | both | yes | yes |
| F3 | "ε/2 off the wall, either way, is read" is true of the question but not always of the gate, and the leaning row discards `got.sides` (`record_ties.rs:4650-4675`, PR body). | MINOR (3) | MINOR (1) | both | yes | yes |
| F4 | Text the PR made stale: the `clearance.rs` (about 8314-8329) argument that no fixture's slit face has a chart in reach, and "planar face" wording in `ties.rs` and `rest_facts.rs`. | MINOR (4) | MINOR (4) | both | no | no |
| F5 | On a seamed wall, a good body whose edge lies on the ruling opposite the seam and crosses a rim is refused `Uncertified { arm: Departure }`. | MINOR (5) | — | A only | yes | — |
| F6 | The doc credits `line_on_quadric_carrier` alone for bounding the ruling's width, when the confirm's `AxisParallel` and the end sides are what stop a lean round the axis. | NOTE (6) | — | A only | yes | — |
| F7 | Two cavities of one solid touching along the ruling, or a rod's cavity against its wall, refuse `FaceThroughEdgeWedge` though the surfaces do not cross. | NOTE (7) | — | A only | yes | — |
| F8 | A valid body is refused by the confirm where the edge runs past the closed rim's own vertex. | — | NOTE (5) | B only | — | yes |
| F9 | Valid near-tangent bodies refuse, one-sidedly: one handedness passes and its mirror is `Uncertified`. | — | NOTE (6) | B only | — | yes |
| F10 | An edge leaning round the axis by 1e-9 rad or more is refused at ε 1e-9, which the PR body does not mention. | — | NOTE (7) | B only | — | yes |
| F11 | `a_slits_end_at_the_rim_and_recorded_on_the_wall_alone…` is red under none of the six breaks run, and the PR body names none for it. | — | NOTE (8) | B only | — | yes |

Matching notes:

- **F1:** A also says the reading duplicates `census::cut_on_boundary`. B says so only in its style answer Q1. The shared defect is the unchecked meeting.
- **F4:** both cite the clearance comment, `ties.rs:109` and `rest_facts.rs:380` and `:640`/`:642`. A alone adds `ties.rs:903` and the `slits` field of `PointTies` (about `clearance.rs:7331`).
- **F6 and F10, the one close call:** both rest on the same behaviour, a lean round the axis stopped by the confirm or the end sides. A's defect is a doc naming the wrong guard; B's is a refusal the PR body omits. Kept apart as different defects at different places. Counts under a merge are given below.
- **F11:** A's style answer Q3 criticises the same row for a different reason (it discards the confirm's count), so it is not a match.
- **Run in F11:** B does not label it "demonstrated"; it is coded so because it reports the outcome of breaks B ran.

## Contradictions

None: no statement in one review is denied by the other. Nearest points:

- **Missing edge-face record.** A: "the tie reading says nothing", and it did not get the question's answer (none after 9 minutes). B: it "refuses on the pair budget, unnamed". B has an answer where A has none.
- **Slip.** A: "this is the shared rim's concession, not a new one". B: "the concession is up to 1.25ε, not one", and the PR body's heading "the edge's one ε" does not say so. Both derive 1.25ε and both say the claim holds; they differ in emphasis.
- **`cells_in`.** A (Q1): it "repeats the carrier check and runs of `sweep_edge_in_curved_face`". B (idiom rating): "`cells_in` and `reads_inside` give one home each". A difference of judgement; B does not address A's point.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| Idiom and structure | 3 | 4 |
| Test quality | 4 | 3 |
| Honesty of docs and comments | 3 | 3 |

## Counts

| severity | both | A only | B only |
|---|---|---|---|
| MAJOR | 0 | 0 | 0 |
| MINOR | 4 | 1 | 0 |
| NOTE | 0 | 2 | 4 |
| total | 4 | 3 | 4 |

- 11 distinct findings. A raised 7 (5 MINOR, 2 NOTE); B raised 8 (4 MINOR, 4 NOTE). All four shared findings have the same severity in both.
- Demonstrated by a run: A 6 of 7, B 7 of 8. The exception in each is F4, by inspection. All unilateral findings are demonstrated (A 3 of 3, B 4 of 4).
- If F6 and F10 were merged: 10 distinct; both 5 (4 MINOR, 1 NOTE), A only 2 (1 MINOR, 1 NOTE), B only 3 (NOTE).
