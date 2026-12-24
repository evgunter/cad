# PR 10435 (SCALAR, which way a planar loop turns)

- **Protocol:** 1a8bbd36424
- **Unit:** SCALAR; `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 2; PR 10435, into main
- **Letter and tier:** H, dual, concurrent pair. Reason: every operation that builds a planar face goes by this reader, and a turn read the wrong way builds the face inside out.
- **Draw:** byte 109, arm **OF**, 2026-12-24 06:32Z
- **Frozen head:** `518a6847c02`, named in both prompts; the brief was one file, and the prompts differed in the label alone

## Models

| Agent | Model |
|---|---|
| Implementer | Opus 5.6 (`claude-opus-5-6`) |
| Fix pass (the same agent) | Opus 5.6 (`claude-opus-5-6`) |
| R1 | Opus 5.6 (`claude-opus-5-6`) |
| R2 | Fable 5.2 (`claude-fable-5-2`) |
| Blind coder | Opus 5.6 (`claude-opus-5-6`) |
| Orchestrator | Opus 5.6 (`claude-opus-5-6`) |

## Quality of the implementation

| | R1 | R2 |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 0 / 7 / 4 | 1 / 5 / 3 |
| Idiom and structure | 3: half of `turn.rs` is a search with ten or so tuned constants; one payload built by hand in four places | 3: the point beside an edge decides nothing that the area does not; the attempts share state |
| Test quality | 3: six of nine mutants red; three guards pinned by no row | 3: the dropped edge's allowance is pinned by no row; the row on wide loops cannot show a miss |
| Honesty of docs and comments | 3: the count of what the search misses did not hold on other shapes | 2: the stated bound on refused loops is false, a refusal is not mentioned, two sites keep the old predicate's prose |

The reviews gave no numbers. The orchestrator set these ratings from each report's own evidence, unblinded.

- **MAJORs:** R2, DEMONSTRATED: the merge refuses a face at the first ring whose turn is not read, where another loop is certainly the outline and main merges. R1 raised the same as a MINOR, and said that whoever counts any refusal that main did not make as MAJOR should count it.
- **Spec deviations:** reported: a step off an edge in place of a ray, check 6 reading thin loops both ways, the symbolic log no longer seeing a turn as a choice, and a point believed only with the area. **Silent: one**, the MAJOR above, named silent by both reviews.
- **Hosted CI on the first pushed head:** its jobs did not run. The PR was a draft.
- **Fix pass:** @@FIX@@

## Quality of the reviews

Adjudicated by the orchestrator, **unblinded** (it dispatched both). By each report's own numbers:

| Finding | Adjudication |
|---|---|
| R2: 1, 4, 5, 7, 8 | TAKEN |
| R2: 2, 3 (loops with a deep point are refused; the answer moves with the starting edge) | TAKEN as a tracker row, a *Not yet* and a pinned row; the search is not rebuilt in this PR |
| R2: 6 (check 6 names a thin loop that is inside out) | Ruled for the code and against the implementer's brief; the body corrected |
| R2: 9 | asks nothing |
| R1: 1, 2, 3 | DUPLICATE of R2's 1, 2, 3 |
| R1: 4, 5, 7, 8, 9, 10, 11 | TAKEN |
| R1: 6 (three guards without a row) | TAKEN; its first part is a DUPLICATE of R2's 5 |
| Style, R2: 1 to 5, 7 to 10 | TAKEN; 6 is taken with the pinned row |
| Style, R1: all but two | TAKEN; the third mechanism is settled by R2's 4, and the random rows' shapes by the tracker row |

- **Executed:** both. R1: the rows at three ε, nine mutants, 1,388 loops in tilted planes, `sweep`'s thin prisms, 104 rows of the suites that it moves. R2: head and base built side by side, 71 rows at three ε, two mutants, eight rows of its own; its one attempt at the whole suites was killed for memory and not repeated.
- **Coding** (blind, byte 229, A = R2): 33 rows, **10 bilateral, 23 unilateral**: 10 of R2's (2 NOTE, 8 style) and 13 of R1's (5 MINOR, 3 NOTE, 5 style). Of the unilateral ones, four are demonstrated, all of them R1's MINORs.
- **Tally candidates:** none. The one MAJOR is bilateral.
- **Reports kept:** `analysis/opus-first/scalar-loop-turn`, `reports/` (both reports, A, B, the coding) and `draws/PR-10435.md` (the bytes).

## Time

| Phase | Wall clock |
|---|---|
| Implementation | 662 min (2026-12-23 19:29Z to 2026-12-24 06:31Z), waits for PR 10104 and for quiet files included |
| R1 | 54 min (06:35 to 07:29Z) |
| R2 | 53 min (06:40 to 07:33Z) |
| Fix pass | @@FIXTIME@@ |
| Dispatch to merge | from 2026-12-23 19:29Z; @@ROWTIME@@ |

## Tokens

| Phase | Output | Cache read | Cache write | Uncached input |
|---|---|---|---|---|
| Implementation | 386,343 | 61,967,175 | 1,471,642 | missing |
| R1 | 67,150 | 11,150,029 | 271,848 | missing |
| R2 | 66,300 | 9,616,413 | 206,356 | missing |
| Fix pass | @@FIXTOK@@ |

## Unusual

- Both reviews were created at 06:33Z and refused a machine until the organisation had room, so R2 started five minutes after R1. Neither had read anything before it started.
- The implementation ran in two workers. Its token count is the session's when the fix pass started, and whether it holds the first worker's is not known.
- The author added a table of timings to the PR's body at 06:51Z, while both reviews ran. No code moved.
