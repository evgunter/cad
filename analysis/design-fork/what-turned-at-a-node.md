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

## Round 2 (dispatched 2026-12-13T01:14Z)

Each designer is shown the other two round-1 replies (by file, labelled) and `probe/briefs/fork-turn/round-2.md` (same commit), which states the one point and asks each for its `For Ev` section as it stands now.
