# Design fork: what turned at a node, between two runs

Program BOXFINISH; row
`work/boxfinish/two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check.md`.
Protocol `01b2fbcb3f4`. Drawn 2026-12-13T00:49:57Z at the designers'
dispatch.

- First byte: **16** (below 86) → three designers.
- Second byte: **16**; 16 mod 3 = 1 → Fable is **B**; the two Opus
  designers are **A** (first dispatched) and **C** (second dispatched).

Sessions and served models are added below once dispatched.

## Dispatched 2026-12-13T00:50:53Z–00:50:57Z, concurrently

Statement: `probe/briefs/fork-turn/statement.md` on `boxfinish/briefs`
at `4cc231a8ad3` (the problem only; the implementer's three candidate
states were not handed on).

| label | session | configured model |
|---|---|---|
| A | `session_013QoYWXFA9cgZkZcsWMnPJa` | `claude-opus-5-5` |
| B | `session_013QoYWXizTvzuvSifFvfCe3` | `claude-fable-5-2` |
| C | `session_013QoYWXf93E8MJqAScaTcPw` | `claude-opus-5-5` |

Served models (`get_session`'s `last_served_model`) are added when the
first reports are in.

## First reports, as delivered (before any reconciliation)

Raw reports are kept privately (`~/.local/share/cad-work/fork-turn-raw/`) and on the briefs branch once all three are in.

- **A** (00:56Z). Answer: one question; one record per node (standing, decisions, marks, failed nodes included) and one comparison that reads what steers first (choices and their marks), a check only where every choice agrees; each reader takes the part its sentence can say. Where a check and a later choice both turn, the drive names the CHOICE (today: the check). Separable third point: the certificate should compare marks too (a leaf whose marks differ certifies today). Argument: a check steers nothing, so the choice is what took the leaf to another build. Confidence: likely (order: sure; marks in the certificate: likely, pending a measurement). Rejected the framing: partly (says the brief's three alternatives are each true in one place). Ratified text: yes (one sentence added to E6 on which decision is named; E6's compared record to include marks).
- **B** (00:57Z). Answer: two questions, one comparison computed once (`standing`, the path reading over choices and their candidates, and the list of checks answered otherwise on the stretch both runs built alike); each reader a projection. Where a check and a later choice both turn, the drive names BOTH in record order; the resolver the choice. Marks stay out of the certificate (not scalar-independent). `Parted { node, step }` should say what parted. Argument: E6 asks which decisions were answered with the other sign, plural; the resolver asks why a name is gone, which only a choice can cause. Confidence: likely (two-question reading: sure). Rejected the framing: corrected three of the brief's cases. Ratified text: yes (E6's `Parted { node, step }` signature line reworded).
- **C** (00:58Z). Answer: one answer with two parts computed once (the branch: first difference along choices and their candidates; the checks: first difference along checks over the stretch where the branch is shared; plus standings). The drive names every turn in either part (the choice and the check, each with its role); the resolver reads the branch only; the parity test reads the same answer. Where a check and a later choice both turn, the drive names BOTH, the choice first. Marks stay out of the certificate; `Parted.step` stays. Argument: a check can legitimately answer otherwise at a leaf, so choices-only would make it `Parted`, a kernel defect, falsely; whole-record would tell a user a check removed a name. Confidence: likely. Rejected the framing: partly ("three engines" overstates; one comparison composed three ways). Ratified text: no change.

## Served models and figures at the first reports (`get_session`, 2026-12-13 ~01:00Z)

| label | last served | cost_usd | output | cache read | cache write | input |
|---|---|---|---|---|---|---|
| A | `claude-opus-5-5` | 1.60 | 15,869 | 2,705,940 | 92,019 | 47 |
| B | `claude-fable-5-2` | 2.70 | 22,228 | 1,259,947 | 97,535 | 20 |
| C | `claude-opus-5-5` | 1.59 | 19,553 | 2,639,290 | 83,971 | 47 |

Reports verbatim: `probe/briefs/fork-turn/round-0/{A,B,C}.md` on `boxfinish/briefs`.

## Round 1 (dispatched 2026-12-13 ~01:03Z)

Each designer is shown the other two first reports (by file, labelled) and `probe/briefs/fork-turn/round-1.md`, which lists the five points where the orchestrator reads them as differing: what the drive names when a check and a later choice both turn; the extent of the checks' part; marks in the certificate; what `Parted` carries; whether ratified text changes.

## Round 1 replies (all in by 2026-12-13T01:02Z)

Verbatim: `probe/briefs/fork-turn/round-1/{A,B,C}.md` on `boxfinish/briefs` at `5fb27b3e228`.

What moved:

- **A** moved on all five points: names the choice FIRST and then the check(s) (was: the choice alone); reads checks over the stretch before the branch's first difference (was: only where every choice agrees); WITHDREW marks in the certificate after checking `sweep/src/blend/reach.rs` (`sure`, `sure_below`, `fine` depend on box width by construction); adopted "`Parted` says what parted" (`Parted { node, standing, at }`); dropped its proposed order sentence in E6. Ratified text now: the `Parted` signature line only.
- **B** moved on one: where a check and a later choice both turn, the choice first and then the FIRST check difference only (was: both in record order, every turned check), giving as its reason that a turn carries no subject, so several turned checks of one predicate are indistinguishable entries. Otherwise unchanged.
- **C** moved on three: every turned check on the shared stretch, until the check sequences fall out of step (was: the first only); `Parted { node, at }` (was: `step` stays); ratified text: the `Parted` signature line (was: none). Withdrew its false "failed after no turn is Parted".

After round 1 the three agree on everything except one point, where positions crossed: the checks' part holds every turned check on the shared stretch (A, C) or the first check difference only (B). A smaller difference: whether `Parted` also carries the standing (A) or not (B, C).

## Round 2 (dispatched 2026-12-13T01:07Z)

Each designer is shown the other two round-1 replies (by file, labelled) and `probe/briefs/fork-turn/round-2.md` (same commit), which states the one point and asks each for its `For Ev` section as it stands now.

## Round 2 replies (in by 2026-12-13T01:08Z)

Verbatim: `probe/briefs/fork-turn/round-2/{A,B,C}.md` on `boxfinish/briefs` at `b6de4567f82`.

Positions crossed again on the one point:

- **A** held "every turned check", narrowed to each distinct (predicate, from, to) once; kept `Parted { node, standing, at }`.
- **B** moved BACK to "every turned check until the sequences fall out of step" (its round-1 reason was about rendering, a count); held `Parted { node, standing, at }` weakly.
- **C** moved BACK to "the first check difference only", on a new argument: `Role::Check` promises a check cannot change what is built, not which checks follow (`k_stats::checking`'s doc: a decision inside a check "only feeds that check"), so later entries under a shared predicate name can be different questions. Held `Parted { node, at }`.

## Round 3 (dispatched 2026-12-13T01:09Z; replies in by 01:10:32Z)

Each designer shown the other two round-2 replies and `probe/briefs/fork-turn/round-3.md` (same commit), which set the two incompatible statements side by side and asked each to settle against the tree: after a check turns, are the following checks the same questions in both runs; what does naming a later entry claim; what the checks' part then holds.

Verbatim replies: `probe/briefs/fork-turn/round-3/{A,B,C}.md` at `414e94df4d6`.

- **A** moved to the first check difference only (read `topo/src/side_reader.rs` `cast_aims` / `climb`: `Aimed::Side` answers, `Aimed::SetAside` casts the next face's ray under the same names); conceded `Parted { node, at }`.
- **B** moved to the first check difference only ("my round-2 argument was wrong"; read the side reader and the `checking` scopes in `validate.rs` and `finish.rs`); moved to `Parted { node, at }`.
- **C** unchanged on the first check difference; moved to `Parted { node, standing, at }`.

**Agreed after round 3:** everything, the checks' part included (the first check difference only, same type and rule as the branch). The one remaining difference is a detail each stated as resting on a fact for the implementer to enumerate: whether a parting in the branch or in the checks can come with differing standings (then the standing is its own field; A and B say it cannot, C says a branch-end parting with built→failed can). The turn-engine lane was asked for that enumeration at 01:12Z.

## Totals at the end (`get_session`, 2026-12-13T01:11Z)

| label | last served | cost_usd | output | cache read | cache write | input |
|---|---|---|---|---|---|---|
| A | `claude-opus-5-5` | 3.18 | 31,096 | 7,137,100 | 140,723 | 1,711 |
| B | `claude-fable-5-2` | 5.24 | 42,356 | 5,505,766 | 151,792 | 1,680 |
| C | `claude-opus-5-5` | 3.38 | 37,715 | 7,480,090 | 139,730 | 1,715 |

Token count used in the row (input + output + cache write; cache reads left out and stated): first report A 107,935, B 119,783, C 103,571; total A 173,530, B 195,828, C 179,160.

## Round 4, dispatched 2026-12-13T04:30Z (after the `[ev]` PR 9088 opened, before Ev answered)

The implementer's enumeration came in with PR 9101's report (04:25Z): the drive builds `Parted` only past `classify_replay`'s failure arm, so every `Parted` stands (built, built) (34 constructions measured: 30 at a mark in the branch, 3 at another step in the branch, 1 the checks' record ending); differing standings never reach it, and two of `step`'s three meanings are unreachable from the drive. The round-3 reports left the standing's place to this fact, and it also bears on two of the four arms proposed for `at`.

One identical message to A, B and C (the fact as the author's claim, to be checked in the tree; the question "given the fact, what should a `Parted` leaf's refusal say, as a final state"; no candidate answers; none has seen another's answer). The message as sent is `round-4-message.md` beside this file. PR 9088's body is updated when the answers are in.

## Round 4 answers, 2026-12-13 04:29Z (all three within a minute of each other)

- **A**: `Parted { node, at }`, `at` either the choices parted or the checks parted, each with its kind (a mark with its query, another step, ended) and its step counted on that walk; no standing field and no standings-only or no-record arm; the two fallbacks in `turn_at` become `unreachable!`. Checked the fact at `4d42488e6e` and found no path the author missed. Moved: dropped two of its four arms.
- **B**: the same final state. Checked the fact by reading; named one path closed only if the drive refuses a stopped run before a leaf is classified (an absent node), which it had not traced. Moved: dropped the two arms that carried standings.
- **C**: the same final state. Checked the fact; the absent-node door read as a doc claim, not re-traced. Moved: withdrew its separate `standing` field.
- **Agreed.** The orchestrator traced B's open path: the leaf replay returns `Stopped` for a run whose outcome stopped short before `classify_replay` is called, and the witness is refused the same way at the drive's entry (`drive.rs` at `4d42488e6e`).
- PR 9088 updated in place before Ev answered (`3ea2afd3910` on `boxfinish/ev-parted-says-what-parted`): E6's comment on the signature line, the row, the fork-log row's rounds and recommendation (labels only), and the body (the proposal, a paragraph on what changed, each designer's `Parted` paragraph replaced by its round-4 `For Ev` text verbatim). The answers as delivered: `probe/briefs/fork-turn/round-4/` on `boxfinish/briefs` at the commit after `202ce60c81d`.
