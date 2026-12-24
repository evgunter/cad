# Blind coding of reports A and B, PR 10518

Coded from `protocol.md`, `A.md` and `B.md` only. The code and PR were not opened, so nothing here says which report is right.

## Findings table

"Style" = raised only under the report's Style or Ratings heading, with no severity. "Unlabelled" = stated in the claims section, with no severity. Paths are `crates/topo/src/injective.rs` unless given.

| # | Finding | A severity | B severity | Side | A evidence | B evidence | Demonstrated or by inspection |
|---|---|---|---|---|---|---|---|
| 1 | The refusal half of the ledge body never reaches the new stage (all five tilts refuse `TangencyUnread` between faces 1 and 4); `is_err()` takes any error; "Red if the rim's bend alone answers for the dip" is unsupported. Class: refusal rows that do not name the refusing pair | MINOR | MINOR | bilateral | Finding 1, Q3: same refusals with the stage off and with it asking no facts | MINOR 1, Q3: same refusal under the same two switches, traced; `walked_out` helper unused | Demonstrated (both); the class by inspection |
| 2 | `departure`'s list, "the one place they are listed", omits the new stage and still says a carrier must sign every piece | MINOR | MINOR | bilateral | Finding 2, first bullet (25773, 25734) | MINOR 2 (25732-25775) | By inspection (both) |
| 3 | `held_to_facts` doc still says every tangent edge leaving `v` is asked for its facts | MINOR | - | A-only | Finding 2, second bullet (24949) | - | By inspection |
| 4 | `every_piece` doc claims to be the rule's one home; the new stage spells its own `iter().all`, vacuously true on no pieces | MINOR | - | A-only | Finding 2, third bullet (27110), Q5 | - | By inspection |
| 5 | Stage guards that cannot fail (`node` already implies no near edges, so `creased` is vacuous); `two` has no row guarding it | NOTE | MINOR | bilateral | Finding 4: guards forced true, 646 `presentation_rows` green | MINOR 3: all three removed, topo lib fast set unchanged | Demonstrated (both), with an inspection argument |
| 6 | The stage costs time on tangency-rich pairs it does not free, and the PR body does not say so | NOTE | - (claim 8 says none measurable) | A-only | Finding 3, Q6: 11.4 s against 7.0 s over 7,554 pairs; control 7.6 s against 6.7 s | - | Demonstrated; causes by inspection |
| 7 | Only order-two carrier readings are set aside; PR body item 2 is broader than the code (lost certificates, not soundness) | NOTE | - | A-only | Finding 5 | - | By inspection |
| 8 | All three new body tests are in the default nextest filter's `not (…)` list, so PR lanes run only the two unit rows | NOTE | - | A-only | Finding 6 | - | By inspection (A gives no label; it reads a config file) |
| 9 | The PR's mutant table undercounts: "stage without facts" also reddens `a_tangent_pair_is_parted_across_its_edge_past_the_band` | NOTE | - (claim 9 says the ledge unit row only) | A-only | Finding 7, claim 9 | - | Demonstrated |
| 10 | The stage also frees the ledge against the cone; the PR body names only the cylinder, and no unit row covers a cone | - | NOTE | B-only | - | NOTE 4: trace shows pairs (1,4) and (1,13) certified | Demonstrated (trace); missing row by inspection |
| 11 | A fact of the end no longer asked is not consulted: a contrary tie on edge 2 still certifies. B calls this correct by design | - | NOTE | B-only | - | NOTE 5 | Demonstrated |
| 12 | The ledge body falsely refuses at drops between those that build (near 300 ε at 1e-9) | unlabelled | NOTE | bilateral | Claim 7: 1e-6 and 3e-7 refuse, 1e-4 and 1e-5 build; blames FaceKey 14, a pair the change does not free | NOTE 6: 30 ε and 1e4 ε build, 300 ε refuses; also 30 to 1e4 ε at 1e-12; "unsure whose" | Demonstrated (both) |
| 13 | `InjectiveRead::Corner` gains a use its enum doc and `docs/predicate-dimension-audit.md` do not list | - | NOTE | B-only | - | NOTE 7 ("likely") | By inspection |
| 14 | `off` duplicates `side_of`'s order-two arm, and nothing ties the two | style | style | bilateral | Ratings, Q1 | Ratings, Q1 | By inspection (both) |
| 15 | `held_to_facts` takes `(side, toward)` as a loose tuple; pass the `Tangent` | style | style | bilateral | Q7 | Q7 | By inspection (both) |
| 16 | The stage asks `parted` again for pairs already read | NOTE (as a cause of 6) | style | bilateral | Finding 3, last bullet | Q7 | By inspection (both) |
| 17 | The stage's nine-line comment holds a soundness argument that belongs on the departure page | style | - | A-only | Q2 ("likely") | - | By inspection |
| 18 | `first_order` grows by one more reading, its order explained in place each time | style | - | A-only | Q8 ("unsure") | - | By inspection |
| 19 | The corner row hands `held_to_facts` hand-made ways, so `tangent_at`'s own assignment is guarded only through the ledge row | - | style | B-only | - | Q3 (41583, 24500) | By inspection |
| 20 | `held_from_apex` still asks every edge at the vertex; the same false refusal may exist there | - | style | B-only | - | Q4 ("unsure") | By inspection |
| 21 | `Tangent::toward` is documented as the way from the vertex but is an unnormalised derivative hull over the piece | - | style | B-only | - | Q5 (24440-24442) | By inspection |

### Judgement calls

- **Coding criteria.** `protocol.md` takes its bilateral/unilateral criteria from a dual-review protocol I was not given. I used: bilateral when both reports state the same defect, wherever in the report and whatever the severity.
- **A's finding 2 is split** into 2, 3 and 4: three separate texts, of which B names one. Unsplit, it would be one bilateral row.
- **Row 1 keeps the wider class** in the same row, since both reports present it as the class of that finding.
- **Row 5 keeps `two`** with the dead guards, since both reports bundle them.
- **Row 12 is bilateral** although A reports it as a claim result, not a finding, and attributes it outside the change. If only labelled findings count, it is B-only.
- **Row 16 is bilateral** although A gives it only as a likely cause of the cost.
- **Row 11 is counted** because B numbers it as a finding, though B says the behaviour is correct.
- **Rows 6 and 9 are A-only**: B addressed both subjects and reported the opposite, so they are also under Contradictions.
- **Style remarks are counted** as rows; Counts gives the figures without them too.

## Contradictions

1. **Mutant "stage without facts" at 1e-9 (row 9).** A: it reddens the ledge unit row and `a_tangent_pair_is_parted_across_its_edge_past_the_band`, so the PR's table undercounts. B: the table reproduced, "the ledge unit row only". This is a direct conflict; the reports do not show whether they ran the same tests or built the mutant the same way.
2. **Cost (row 6).** A: about 45% more (debug build, 7,554 uncertified pairs chosen to be tangent), "not a whole-suite figure". B: "none measurable" (882 s against 881 s, a 14-body run at 1e-6). The conclusions differ but the populations do too, so both measurements can be true.

Differences that are not contradictions:
- Row 12: A assigns the refusal to a pair outside the change; B is unsure whose it is.
- Row 5: NOTE in A, MINOR in B.
- Stale docs: A lists three, B "one stale listing". B does not say the other two are current.

Both reports find no wrong certificate and hold claims 1 to 5.

## Ratings

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE, as each report numbers them | 0 / 2 / 5 | 0 / 3 / 4 |
| Idiom and structure | 3 | 3 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 3 | 4 |
| Executed or read only | executed (mutants, fuzz, bodies, fast set) | executed (mutants, fixtures, bodies, fast sets) |

## Counts

| | All rows | Without rows that are style in every report raising them (14, 15, 17-21) |
|---|---|---|
| Distinct | 21 | 14 |
| Bilateral | 7 (1, 2, 5, 12, 14, 15, 16) | 5 (1, 2, 5, 12, 16) |
| A-only | 8 (3, 4, 6, 7, 8, 9, 17, 18) | 6 (3, 4, 6, 7, 8, 9) |
| B-only | 6 (10, 11, 13, 19, 20, 21) | 3 (10, 11, 13) |

MAJORs: A 0, B 0, so none to share.

Unilateral by severity: A-only 2 MINOR, 4 NOTE, 2 style. B-only 0 MINOR, 3 NOTE, 3 style.
