# Blind correspondence coding: PR 8459, reports A and B

Coded attribution-stripped under rules 5, 6 and 7 of `docs/DUAL-REVIEW-PROTOCOL.md`.
Inputs read: those three rules, `A.md`, `B.md`. Nothing else: no code, no git history, no other file of this directory.
This document codes correspondence only. It does not judge which report is right about the code.

## Identifiers

- `A-MAJOR-n`, `A-MINOR-n`, `B-MINOR-n`: the report's own numbering (A numbers MAJOR 1–3 and MINOR 4–13 in one run; B's `M1` is `B-MAJOR-1`).
- `A-NOTE-n`, `B-NOTE-n`, `A-STYLE-n`, `B-STYLE-n`: the n-th bullet of that section, in the report's order.
- `A-DEV-n`, `B-DEV-n`: the n-th SILENT spec deviation, in the report's order.
- `A-CLAIM-n`, `B-CLAIM-n`: a finding stated only in the per-claim result for claim n.
- A letter suffix (`A-MINOR-5a`) splits one numbered finding that carries several separable defects.

## Verdicts (rule 5 ladder) and rubric

| | A | B |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| Idiom and structure | 4 | 4 |
| Test quality | 2 | 2 |
| Doc and comment honesty | 3 | 3 |

Same rung, same three scores. The weight behind the rung differs: A rests it on three MAJORs, B on one (the bilateral one).

## Matched findings (BILATERAL)

| # | A id | B id | Substance | Code | Shared part / unilateral part |
|---|---|---|---|---|---|
| 1 | A-MAJOR-1 | B-MAJOR-1 | The node-store rows are red on the head in every build made ("retrying: the drive has more than one leaf", line 136); the PR body's "built alone, 3 leaves, rows pass" does not reproduce; feature sets do not differ between the alone and joint selections; the door certifies the 1e4·ε pad whole so the fixtures' premise is gone; a real by-build difference would have been a D9 break. | BILATERAL, MAJOR / MAJOR, no severity divergence | Shared: all of the substance column. A only: the merge base passes the premise; red also with the midpoint fix reverted; a demonstrated shared-`CARGO_TARGET_DIR` mechanism that hands back the base's binary (B only guesses "stale target, another head, or another profile"); the stated consequence that claim 8 at drive level is untested. B only: failure counts per run (3 of 3), a second failing site (line 820), and the statement that the third row was not run. |
| 2 | A-MINOR-5a | B-MINOR-1 | The author's unit enclosure row is green under unsound mutants that only the reviewer's probe catches. | BILATERAL, MINOR / MINOR | Shared mutants (4): remainder halved, reciprocal derivative sign, `atan2` ∂/∂x sign, straddling `select` reading one arm. A only: straddling `abs` as identity, unscaled remainder in `lin`, range not rounded outward. B only: coefficient rounding deviation dropped in `make`. (A's outward-rounding mutant and B's coefficient-deviation mutant are both rounding-soundness gaps; whether they are one gap is for the unblinded adjudicator.) |
| 3 | A-MINOR-5c | B-MINOR-2 | No author row is red where the memo is kept across a moved bracket; a reviewer row is. | BILATERAL, MINOR / MINOR | Fully shared. |
| 4 | A-MINOR-5d | B-MINOR-3 | No author row is red where the door reads the expression alone in place of the intersection with the value. | BILATERAL, MINOR / MINOR | Fully shared. |
| 5 | A-MINOR-9 | B-MINOR-5 (also B-DEV-2) | `decide_sign` returns on an unsettled door read before the report renders the blocking node. | BILATERAL, MINOR / MINOR (confidence: A sure, B likely) | Shared: the early return and the lost report. B only: the same early return turns an Invalid margin into Undecided when `Checked` reads but straddles, a class change the body does not state. |
| 6 | A-MINOR-10 | B-MINOR-4 (also second half of B-DEV-3) | `Sym::enclosure_over_the_box` is public, has no caller and no test, and `clippy.toml` names it as the sanctioned route. | BILATERAL, MINOR / MINOR | Shared: all of the substance column. A only: the census names it too. B only: its empty-meet arm returns `None`, which its doc reads as "the value is invalid and no member is defined". |
| 7 | A-MINOR-11 (also A-CLAIM-7, first site) | B-MINOR-6 | The `#[expect]` reason on `upper` ("it decides no margin") is false: `mate/solve.rs:443` decides a sign by `e.upper() < 0.0`; the code predates the unit, the reason text is the unit's. | BILATERAL, MINOR / MINOR | Fully shared. |
| 8 | A-STYLE-2 | B-MINOR-7 | The inline meet in `make` (`read.rs:456-461`) declines silently on the same condition that `meet` debug-asserts. | BILATERAL, **severity divergence: A style (Q1) / B MINOR** | Shared: the `make` vs `meet` inconsistency. A only: a third spelling, `Interval::meet_readings`, which poisons. B only: the framing that "empty intersection is debug-asserted" covers one of two sites. |
| 9 | A-MINOR-12 | B-NOTE-2, B-STYLE-8, B-STYLE-10 | The read-door gate has blind spots; a bracket comparison on `own_number()` inside `sym/` stays green. | BILATERAL, **severity divergence: A MINOR / B NOTE and style** | Shared: the `own_number()` comparison the gate does not see. The reports differ on whether the script already names it (A: "beyond the one the script names"; B: "stated in the script"). A only: a function-pointer call of `sign_within` stays green; the census counts a `cfg(not(test))` span as test-only. B only: gate half 1 reads a `#[cfg(test)] #[path]` file under `sym/` as production (a false red); the door's sites are pinned as three verbatim source lines so a reformat is red; `own_number` is `value` under a second name. |
| 10 | A-MINOR-7b | B-CLAIM-13 (also B-MAJOR-1 fourth bullet) | The comment at `a_nodes_result_…:288` says the pad certifies whole at 1e4·ε, directly above `retrying(1.0e4, tol)`: it contradicts its fixture. | BILATERAL, **severity divergence: A MINOR / B unrated per-claim remark, also used as evidence in its MAJOR** | Fully shared. |
| 11 | A-STYLE-3 | B-STYLE-1 | The midpoint fix reached `mid` (`bracket_mid`) but `read.rs:629` still reads `mid_param`; a bracket near `f64::MAX` declines there. | BILATERAL, style / style (A likely, B sure) | Fully shared. |
| 12 | A-STYLE-4 | B-STYLE-4 | A doc comment for `Tally` sits on `Path` (`read.rs:832-836`). | BILATERAL, style / style | Fully shared. |
| 13 | A-STYLE-8a | B-STYLE-2 | `Method::Declined` is a tally label living inside the method enum. | BILATERAL, style / style | Shared: the double role. B only: it is also a loop arm that never runs. |
| 14 | A-STYLE-8b | B-STYLE-3 | Thread-local instrument state carries "the form settled it" between `read_in` and `decide_sign`. | BILATERAL, style / style, partial | Shared: the thread-local flag crossing files (both rubrics also call the instrument plumbing awkward or tangled). B only: 180 lines of instrument in the door's file, three thread-locals and a global mutex, a state machine across three files. |
| 15 | A-DEV-5 | B-DEV-3 (first half) | Silent spec deviation: "the enclosure travels with the node" is built as a per-leaf memo keyed by node. | BILATERAL, silent deviation / silent deviation | Fully shared. |
| 16 | A-CLAIM-17b | B-CLAIM-17b | The `Free` (`free_identity`) exception is a decision E12's text does not carry. | BILATERAL, per-claim / per-claim | Shared: the `Free` exception. B only: the hull rule is not in E12 either. |

## A-only findings (UNILATERAL, raised by A, never mentioned by B)

| A id | Severity | Basis as the report states it | Substance |
|---|---|---|---|
| A-MAJOR-2 | MAJOR | DEMONSTRATED on the head; main's side is the author's figure | Certified mass is lost: tilted cut ± 0.05 reads `certified 0 refused 1` at the root; at ± 0.4 four leaves are refused `FlipCrossing` with empty evidence and are not bisected. A did not trace the parting check and says the answer may differ on main after PR 8455. |
| A-MAJOR-3 | MAJOR | DEMONSTRATED, measured | An existing row runs 22× slower (94.2 s against 4.3 s on the merge base); two modules 45 s to 105 s; the 1.03× bound and the twice-main stop rule do not survive it. A-STYLE-7 (no guard on the cost table) traces to the same defect. |
| A-MINOR-4 | MINOR | DEMONSTRATED | The two drive-level tilted-cut soundness rows stay green with the unary remainder dropped and with the product's cross term dropped. |
| A-MINOR-6 (also A-DEV-7) | MINOR | DEMONSTRATED | The normal-form method is close to dead: `climbed` is false whenever the point reading refutes the margin; the cost instrument reads `form (0, 0ns)` on all four documents. |
| A-MINOR-7a | MINOR | BY-INSPECTION | The PR body's "Main's side taken" is false for the node-store files: `a_drive_serves_…:53` still carries the branch's `bracket(1.0e4·ε)`. |
| A-MINOR-8 | MINOR | BY-INSPECTION, plus printed `{}` | `tally.zero_width` can only read empty, so it is no evidence for E6. |
| A-MINOR-13 | MINOR | DEMONSTRATED | The hosted run built the merge ref, not the bare head; its slow set is 122 tests scoped to the diff; `--selftest` runs only nightly. |
| A-NOTE-1 | NOTE | DEMONSTRATED by a row | `meet`'s "kernel bug" assertion is reachable through `param_over` twice and `sign_within`. |
| A-NOTE-2 | NOTE | BY-INSPECTION, unsure | `Checked` decides on `first`'s expression where the value was poisoned by `meet_readings`. |
| A-NOTE-3 | NOTE | reasoning | The value's half of the intersection cannot produce a definite sign; it matters only for an in-band `Zero` and the margin reported. |
| A-NOTE-4 | NOTE | example | A node read twice keeps both remainders (`x·y − x·y` reads ± 2·cross). |
| A-NOTE-5 | NOTE | BY-INSPECTION, likely | `m10_6` golden at ε = 1e-6: the planted flip's `refused sliver_terminal` mass rose while the body says "terminal sliver unchanged". |
| A-CLAIM-7 (second site) | per-claim | sampled | `topo/boolean/face_reading.rs:237-244` decides a raw bracket read outside the door (predates the unit). |
| A-CLAIM-13 | per-claim | read | The `docm9` row no longer tests the search (`PLATE_DEPTH`, `PLATE_CAP` never bind). B discusses the same row and reaches no finding; see the disagreement list. |
| A-CLAIM-16 | per-claim | BY-INSPECTION | `Dual<Sym<Interval>>` would pass the door (no instantiation found). See the note on B-NOTE-3. |
| A-CLAIM-17a | per-claim | BY-INSPECTION | Docs now false and missed: `sym/scalar.rs:35-38`, `:535-608`, and `without_the_algebra`'s doc while it carries `read: true`. |
| A-CLAIM-20 | per-claim | hosted logs | `test (kernel)` is green with its slow-set step skipped; the "18 shared reds" cannot be checked from hosted logs. |
| A-STYLE-1 | style | sure | `read.rs`'s `node()` is a fourth per-op walk over `SymOp`; its derivative rules restate `Dual<Interval>`. |
| A-STYLE-5 | style | likely | `a_free_variable_declines` asserts `is_err()` on a margin that is undecided either way. |
| A-STYLE-6 | style | likely | The module's soundness section names one exception; `scalar.rs` lists three more. |
| A-STYLE-7 | style | sure | The cost table is a measurement with no guard (dedups to A-MAJOR-3). |
| A-STYLE-8c, 8d | style | likely | `Affine::clone_of` copies where an `Arc` could be shared; every literal's form holds a vector of zeros per axis. |
| A-STYLE-9 | style | likely | `SymRules::read` beside `decision_read`; `without_the_reads()` leaves `read` on. |
| A-STYLE-10 | style | sure | `a_drive_serves_…:49-60`: a stale reason, a missing reason, a doc citing "`bracket`'s 1e3·ε" (same file as A-MINOR-7a). |
| A-DEV-1 | silent deviation | read | No tour cost table (the brief names four drives). |
| A-DEV-2 | silent deviation | read | Asks by path are totals, not per leaf. |
| A-DEV-3 | silent deviation | read | No cost against expression size. |
| A-DEV-4 | silent deviation | read | Member rebuilds cover the cut only, not the plate or the tour's first drive. |
| A-DEV-6 | silent deviation | read | The suite differential's text looks pre-merge. |

Count: 29 A-only findings (2 MAJOR, 5 MINOR, 5 NOTE, 5 per-claim, 7 style, 5 silent deviations). A-DEV-7 is folded into A-MINOR-6 and not counted again.

## B-only findings (UNILATERAL, raised by B, never mentioned by A)

| B id | Severity | Basis as the report states it | Substance |
|---|---|---|---|
| B-MINOR-8 (also B-DEV-1) | MINOR | BY-INSPECTION, likely | E12 names five reads through the door; the unit builds one. Validity and the select arm are not through the door and not mentioned. |
| B-NOTE-1 | NOTE | DEMONSTRATED (0.1 % of member checks) | The author's row asserts the member's point reading ⊆ enclosure, stricter than the contract; it can go red on a correct door. |
| B-NOTE-3 | NOTE | BY-INSPECTION, sure | `LaneBox for Dual<T>` is `None`, so `Sym<Dual<Interval>>` over a box decides without the door: a lost read, never a wrong one. |
| B-CLAIM-17a | per-claim | read | The body's first "E12 does not say" sentence is E12's own text on the head. |
| B-STYLE-5 | style | sure | `#[allow(clippy::too_many_lines)]` at `read.rs:555,611` where the unit elsewhere uses `#[expect]` with a reason. |
| B-STYLE-6 | style | unsure | `read.rs:518`: `lin` is handed `f0 − alpha·c` so it can add it back; each pass widens `c` by a rounding. |
| B-STYLE-7 | style | likely | `Min`/`Max` re-spell `between` with a one-sided spread. |
| B-STYLE-9 | style | unsure | One `#[expect]` over the whole of `replay_leaf` (`eval/mod.rs:3987`). |

Count: 8 B-only findings (0 MAJOR, 1 MINOR, 2 NOTE, 1 per-claim, 4 style).

Note on A-CLAIM-16 and B-NOTE-3. Both concern the `Dual` lane and the door, but they name different nestings (`Dual<Sym<Interval>>` against `Sym<Dual<Interval>>`) and say different things (would pass the door, against decides without it). Coded UNILATERAL in each direction. Whether they are one observation is for the unblinded adjudicator; if they are, the counts become 17 BILATERAL, 28 A-only, 7 B-only.

## Per-claim results where the reports disagree

Claims 1, 2, 4, 6, 9, 15, 16, 18, 20 agree and are omitted.

| Claim | A | B | Disagreement |
|---|---|---|---|
| 3 | Held (rows on posed and met readings) | Held by inspection; posed formulas and registered equalities not checked | Partial: held against not checked for part. |
| 5 | Memo held; E6 held by inspection only | Memo held; E6 differential not taken | E6: held by inspection against no result. |
| 7 | Order held; about 20 raw reads sampled, two decide outside the door | Not sampled beyond the 8 census uses | Checked with a finding against not checked. |
| 8 | Unit level held (including separate memos); drive level not verified | First-order held by inspection; normal-form method not established | Normal-form part: held against not established. Both leave the drive level unverified. |
| 10 | Reproduced on the head, not traced; A-MAJOR-2 arises here | Not checked; the two tilted-cut rows pass | Finding against not checked. |
| 11 | **Broken** (A-MAJOR-3) | Not checked | Broken against not checked. |
| 12 | By inspection only, no retention found | Not checked | Inspected against not checked. |
| 13 | **Partly broken**: A-MINOR-7, and the `docm9` row no longer tests the search | Read only, changes "acceptable"; the `docm9` row now pins one-leaf certification "which a door regression turns red"; stale comment at `:288` | Opposite readings of the `docm9` row. Agreement on the stale comment. |
| 14 | **Partly broken** (A-MINOR-4 and A-MINOR-5) | Judged: halved remainder is green (B-MINOR-1); a never-narrower mutant is caught | Agreement on the unit rows; the drive-level half is A's alone. |
| 17 | No ratified clause changed; three stale doc sites | No verdict word; E12 already carries the body's sentence | Different content, no opposed verdict. |

## Totals under rule 6

| Quantity | Count |
|---|---|
| BILATERAL findings | 16 |
| of which MAJOR / MAJOR | 1 (row 1) |
| of which with severity divergence | 3 (rows 8, 9, 10) |
| UNILATERAL, A direction | 29 |
| UNILATERAL, B direction | 8 |
| Unilateral MAJOR, A direction | 2 (A-MAJOR-2, A-MAJOR-3) |
| Unilateral MAJOR, B direction | 0 |
| Unilateral MINOR, A direction | 5 (A-MINOR-4, 6, 7a, 8, 13) |
| Unilateral MINOR, B direction | 1 (B-MINOR-8) |

Unilateral parts inside bilateral findings, recorded but not counted as findings: A direction 6 (rows 1, 2, 6, 8, 9), B direction 9 (rows 1, 2, 5, 6, 8, 9, 13, 14, 16).

### Tally candidates, tested against (a) to (e)

| Finding | (a) UNILATERAL and MAJOR | (b) Defect class | (c) Dedup | (d) Demonstrated by execution | (e) Fair pair |
|---|---|---|---|---|---|
| A-MAJOR-2 | Yes | Code (drive behaviour), as the report describes it | Distinct from A-MAJOR-3. The report says it may only expose a separate parting-check defect it did not trace: for the unblinded adjudicator | The report shows executed head output (`certified 0 refused 1`, refused leaves with empty evidence). The comparison side is the author's figure, not a measured base. Whether that meets (d) is for the unblinded adjudicator | For the unblinded adjudicator |
| A-MAJOR-3 | Yes | Code (measured cost regression); it also contradicts claim 11. Whether it is code-class or claim-only is for the unblinded adjudicator | Distinct from A-MAJOR-2; A-STYLE-7 traces to it and does not count again | Measured timings on base and head, same machine, alternated twice | For the unblinded adjudicator |

On (e): neither report says its review was interrupted by an outage, a kill or a lost session. B says claims 9 to 12 were "Not checked (time)", that it had three hours, and that it made no base build. A also lists items not done. Whether B's time limit counts as truncation, and whether the pair passes item 4 (not read by this coder), is for the unblinded adjudicator.

**Blind tally result: 2 candidates, both in the A direction (B let through what A raised); 0 in the B direction.** On the reports' text both candidates meet (a) and (c) and are stated as execution-demonstrated. The final tally (0, 1 or 2) depends on (b) for A-MAJOR-3, (c) and (d) for A-MAJOR-2, and (e) for the pair, all for the unblinded adjudicator.
