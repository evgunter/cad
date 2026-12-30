# PR 12220 (ATTEMPTS: a pair of edges records what it meets at)

- **Protocol:** 1a309b8744
- **Unit:** `work/attempts/a-box-says-that-two-spans-apart-are-not-one-curve-where-a-member-says-they-are.md` and what PR 10980 did, made again on a fresh branch
- **Letter and tier:** H, dual, concurrent pair, set in the program's log before the draw. Reason: every pair of edges goes through it.
- **Draw:** byte 210, arm **OO**, 2026-12-29 23:32Z
- **Frozen heads:** `a2e317bab5ef2e818c66c9ade283cbdda92ef4ae` (the pair), `224c561de1` (the recheck)

## Models

| Agent | Model |
|---|---|
| Implementer and fix pass | Opus 5.6 (`claude-opus-5-6`), as configured and as last served |
| R1, R2, and R2's recheck | Opus 5.6 (`claude-opus-5-6`), read from their transcripts |
| Blind coder | Opus 5.6 (`claude-opus-5-6`), read from its transcript |
| Orchestrator | Opus 5.6 (`claude-opus-5-6`), as configured |

## Quality of the implementation

| | R1 | R2 | R2's recheck |
|---|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES | APPROVE |
| MAJOR / MINOR / NOTE | 1 / 5 / 3 | 1 / 3 / 4 | 0 / 0 / 0, one phrase left |
| Idiom and structure | 4 | 4 | not asked |
| Test quality | 3: the drawn row has no floor, and two sites are held by no row | 4 | not asked |
| Honesty of docs and comments | 4 | 3: three statements say more than was shown | not asked |

- **MAJORs**, one, found by both and DEMONSTRATED by both: over a box, two spirics that stand apart or end to end are said in silence to be two curves, where a member says one. Main has it alike. The PR cures this for lines and conics, and its text spoke of all spans. Cured.
- **Spec deviations:** none named by either.
- **Hosted CI on the first pushed head:** did not run (a draft).
- **Fix pass** (lines added and removed, merges left out): 273 and 62.

## Quality of the reviews

Adjudicated by the orchestrator, **unblinded** (it dispatched both).

| Finding | Adjudication |
|---|---|
| The MAJOR, and that it was not disclosed | TAKEN, DUPLICATE |
| Members that refuse where the box answers (R2: two lines; R1: a line and a circle) | TAKEN in words, DUPLICATE; the refusals are main's own and stay on file |
| The *Not yet* beside the rule is too short | TAKEN, DUPLICATE |
| The drawn row has no floor (both), and does not compare the record (R1) | TAKEN |
| R1: the arm of two lines not said to be one has no row; the order of a refusal's list has none | TAKEN, both |
| R2: two spiric rows stand on the failing pose and pass | TAKEN |
| R2: bent sketch lines lose silent boxes | TAKEN in the body |
| Another first meeting is read (both); R1's notes on two arcs and on the threshold; R2's on a member's open reading | noted, no work |
| Style | left to the implementer, but for one comment in `census.rs`, TAKEN |

- **Executed:** both, each with a drawn hunt of its own against main and planted faults.
- **Coding** (blind, byte 221, A = R2): 21 rows, **6 bilateral**, **10 unilateral to R1** (2 MINOR, 1 NOTE, 5 style, 2 with no severity) and **5 unilateral to R2** (1 MINOR, 2 NOTE, 2 style).
- **Tally candidates:** none.
- **Reports kept:** `analysis/opus-first/attempts-1229`, under `analysis/opus-first/attempts/PR-12220/` (A, B, R1, R2, coding, draw).

## Time

| Phase | Wall clock |
|---|---|
| Implementation, on this branch | first commit 2026-12-29 09:03Z, frozen 23:19Z; other work ran beside it |
| R1 | 120 min |
| R2 | 82 min |
| Blind coding | 1 min |
| Fix pass | 51 min (12-30 01:35 to 02:26Z), and its checks after |
| R2's recheck | 52 min |

## Tokens

| Phase | As the harness reports a subagent | Output | Cache read | Cache write | Uncached input |
|---|---|---|---|---|---|
| Implementation and fix pass | not a subagent | missing | missing | missing | missing |
| R1 | 240,368 | 66,681 | 9,124,533 | 2,588,419 | 108 |
| R2 | 330,916 | 80,168 | 17,252,695 | 987,042 | 154 |
| Blind coder | 78,689 | missing | missing | missing | missing |
| R2's recheck | 147,347 | 25,847 | 3,096,213 | 855,531 | 42 |

The implementer's session did other units of the program too, and its counts can't be told apart.

## Unusual

- PR 10980, an earlier form of this work, had one full review. That review is no part of this pair.
- Each of the pair saw in a listing that the other's directory exists. Neither opened anything.
- Both were given a second compile lock 13 minutes in, by one message, word for word.
