# PR 11880 (ONEROUND: the order of two crossings along a ray)

- **Protocol:** `1a8bbd36424`
- **Unit:** `work/oneround/a-ray-orders-two-crossings-by-advances-that-its-incidence-rounds.md` (P0) and the two charges of `work/oneround/solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish.md`, built on `oneround/solid-contain-quotients`
- **Letter and tier:** H, dual, concurrent pair. Reason: every classification of a point stands on it, and a wrong side is silent.
- **Draw:** byte 232, arm **OO**, 2026-12-27 11:06Z
- **Frozen heads:** `41a5e69c0b624bbbb210f36a57ad11f51f31d51f` (the pair); `4ab8f266bc3` (the change after the fix pass, read by R1 alone, outside the pair)

## Models

| Agent | Model |
|---|---|
| Implementer, and the fix pass | Opus 5.6 (`claude-opus-5-6`), as its session reports it last |
| R1, in both rounds, and R2 | Opus 5.6 (`claude-opus-5-6`), both |
| Blind coder | Opus 5.6, as inherited from the orchestrator; not read from its result |
| Orchestrator | Opus 5.6 (`claude-opus-5-6`), as configured |

## Quality of the implementation

The first round, which is what the counts are taken from:

| | R1 | R2 |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE | 3 / 4 / 2 | 3 / 4 / 5 |
| Idiom and structure | 3 | 4 |
| Test quality | 2 | 3 |
| Honesty of docs and comments | 3 | 3 |

- **MAJORs**, all DEMONSTRATED:
  - both: a plane's advance is trusted where the crossing is far off and the sine is small, since its lever leaves out the advance over the sine. R1 has wrong whole answers, to 0.99 m off a blade, and a lost cut; R2 the order alone;
  - both: a torus's root is placed off its crossing on a thin ring, and nothing counts it. On main too;
  - R1: `a_side_read_over_a_box_is_every_members` is red at the least ε on 3 of 7 seeds;
  - R2 (R1 has it as a MINOR): changes to the order that no row catches, some of them answering wrongly.
- **Spec deviations:** the torus's row closed on "needs no charge", which is false on a thin ring, SILENT; the reach's rows no longer draw a long reach, SILENT.
- **Hosted CI on the first pushed head:** did not run (a draft); its `merge ref` check failed, since main had gained elliptic cylinders.
- **Fix pass** (lines of `crates` added and removed, merges left out): 1,498 and 1,103. The order by advances and its lever went whole.

## The later read

R1 read the change at `4ab8f266bc3`: APPROVE-WITH-FIXES, 0 / 2 / 2, rubric 4, 4, 4. Its MINORs: two cavities that are twin thin rings are read wrong at more points than the torus's row said, and a doc line of a removed decision headed its successor. It is not in the counts.

## Quality of the reviews

Adjudicated by the orchestrator, **unblinded**.

| Finding | Adjudication |
|---|---|
| The lever; the box row; the mutants; no fast row; the rows' poses | TAKEN, the shared ones DUPLICATE |
| The torus's root | TAKEN as the next unit, a P0 row; the fault is the solver's and is on main. DUPLICATE |
| The reach's draw (R1) | ARGUED DOWN: no decision can turn there, since a met edge's passage is a chord of its carrier. The body says so |
| Thin rings that no longer finish (R2) | TAKEN as a limit in the body, to be counted again behind the torus's row |
| The notes and the stale rows | TAKEN |
| Style | left to the implementer |
| The later read | TAKEN |

- **Executed:** both, in every round: planted changes, points and boxes on the head and on main, Booleans.
- **Coding** (blind, byte 198, A = R1): **8 bilateral**, **3 unilateral to R1** (1 MAJOR, 1 MINOR, 1 NOTE) and **4 unilateral to R2** (1 MINOR, 3 NOTE). Style is counted apart: 6 shared, 13 to R1 alone, 8 to R2 alone.
- **Tally candidates:** one, R1's MAJOR on the box row. The implementer had found the same defect at 12:41Z, before either report was in, and had told the orchestrator alone.
- **The torus's root is counted as one defect**, which the coder left open: the two name different sources of its error. Split, the tally would be three.
- **Reports kept:** `analysis/opus-first/oneround-solid-contain-order`, under `analysis/opus-first/oneround/solid-contain-order/` (A, B, coding, draw). The later read is on `oneround/review-solid-contain-order-632c979f`.

## Time

| Phase | Wall clock |
|---|---|
| Implementation | 2026-12-27 00:26Z to 11:05Z |
| R1 | 427 min |
| R2 | 360 min |
| Fix pass | 2026-12-27 18:16Z to 2027-01-02 02:42Z, with an account outage of about five days in it that is not subtracted |
| R1, the later read | 105 min |
| Dispatch of the pair to merge | 2026-12-27 11:06Z to about 2027-01-02 13:13Z, the same outage in it |

Both reviewers shared one machine and its one build slot.

## Tokens

As the harness reports them.

| Phase | Total | Output | Cache read | Cache write | Uncached input |
|---|---|---|---|---|---|
| Implementation | missing: its session ran other units beside it | | | | |
| R1, first round | 200,202 | 156,452 | 34,223,964 | 7,834,680 | 342 |
| R2 | 364,014 | missing | missing | missing | missing |
| Fix pass | missing, for the same reason | | | | |
| R1, the later read | 198,517 | 59,622 | 9,226,238 | 2,068,198 | 96 |
| Blind coder | 101,890 | missing | missing | missing | missing |

The totals are what the harness gives for a subagent, and do not add up from the other columns.

## Unusual

- **The commits of the unit's branch carry the harness's co-author trailer, which names the implementer's model.** Both reviewers saw the same history.
- R1 stopped some of its own planted runs by a name pattern, and not by their process ids. All the matches that it listed were its own.
