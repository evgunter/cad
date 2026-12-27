# PR 9588 (ONEROUND: the corner readings, text and code)

- **Protocol:** `1a8bbd36424`
- **Unit:** `work/oneround/the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways.md` and `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md`: the code of the rule that Ev approved on this PR, "What an enclosure lets a reader claim". Built and reviewed on `oneround/corner-readings-cand`, then `oneround/corner-readings-main`, and merged into this PR's branch
- **Letter and tier:** H, dual, concurrent pair. Reason: the embedding certificate's walk is what stands between a crossed body and the user, and a wrong reading there is silent.
- **Draw:** byte 14, arm **OO**, 2026-12-24 11:06Z
- **Frozen heads:** `53a61dc5ac02a52b310fa76b027fc628cfa9a417` (the pair); `83a679031f`, `4f111f1a35`, `61aeba0e82`, `19a9f62f46` and `3bd492ad72` (later reads of the fixes, by the same two agents, outside the pair)

## Models

| Agent | Model |
|---|---|
| Implementer, and every fix pass | Opus 5.6 (`claude-opus-5-6`), as its session reports it last. Its session began on 2026-12-18; its version before the frozen head was not read |
| R1, R2, in every round | Opus 5.6 (`claude-opus-5-6`), both |
| Blind coder | Opus 5.6, as inherited from the orchestrator; not read from its result |
| Orchestrator | Opus 5.6 (`claude-opus-5-6`), as configured |

## Quality of the implementation

The first round, which is what the counts are taken from:

| | R1 | R2 |
|---|---|---|
| Verdict | NOT-MERGEABLE-AS-IS | NOT-MERGEABLE-AS-IS |
| MAJOR / MINOR / NOTE | 2 / 6 / 2 | 4 / 5 / 3 |
| Idiom and structure | 3: the width condition has no home, and one enumeration is written three times | 3: the three-way reading is clear in the parts, the width question is scattered |
| Test quality | 3: a row cannot see its defect, and nine of fourteen changes turn no fast row red | 3: rows are named for their defects, but the sizes at the boundary hide one |
| Honesty of docs and comments | 3: the module's statement of what a certificate excuses is false | 3: long and mostly exact, two statements wrong |

- **MAJORs**, all DEMONSTRATED on boundaries made by hand. No body was shown to be certified wrongly. One cause: a reader concedes what lies inside an enclosure and does not ask how wide the enclosure is.
  - both: a cell inside a wide end of a periodic extent reads as holding none of the face, and is certified;
  - both: a cell at a vertex asks its own size and not that of the joint's enclosure;
  - R2 (R1 has it as a MINOR): a shared edge is still named inside an end wider than a joint;
  - R2 (R1 has it as a MINOR): the window at a seam leaves out the seam's enclosure. Measured, and no body reached.
- **Spec deviations:** four against the README's own text (the MAJORs), SILENT. The seam's window moves every clearance question on a seamed face, SILENT. A window's end inside a line's enclosure, and the least ε not run: reported.
- **Hosted CI on the first pushed head:** did not run (a draft).
- **Fix passes** (lines of `crates` added and removed, merges left out): the first, 942 and 746; the later ones together, LATER.

## The later reads

The fix pass was read five times more, since each answer to a finding was itself read. None of these is in the counts: the briefs of the last three differ between the readers, or went to one of them.

| Head | R1 | R2 |
|---|---|---|
| `83a679031f` | NOT-MERGEABLE-AS-IS, 1 / 1 / 3: a vertex named inside an enclosure of any width | APPROVE-WITH-FIXES, 0 / 3 / 3 |
| `4f111f1a35` | NOT-MERGEABLE-AS-IS, 1 / 0 / 2: a side left open inside a thin line hides a crossing along it | NOT-MERGEABLE-AS-IS, 1 / 2 / 1: an edge whose end may lie in the cell is left out, and another line's clip drops the face |
| `61aeba0e82` | NOT-MERGEABLE-AS-IS, 1 / 0 / 2: a cell full of the face reads empty beside an edge whose end is wide | NOT-MERGEABLE-AS-IS, 1 / 1 / 1: an edge named at its joint clips a cell's width of the face |
| `19a9f62f46` | APPROVE, 0 / 0 / 3 | NOT-MERGEABLE-AS-IS, 1 / 1 / 2: a cell reads empty from the gap between two readings of one vertex |
| `3bd492ad72` | not asked | can merge, 0 / 1 / 1 |

Every MAJOR of the later reads is DEMONSTRATED, on a boundary made by hand, and is cured. The orchestrator read the commit that answers the last MINOR (`cad823e66d`).

## Quality of the reviews

Adjudicated by the orchestrator, **unblinded**.

| Finding | Adjudication |
|---|---|
| R1 and R2, first round | TAKEN; the eight shared ones DUPLICATE |
| Style | left to the implementer |
| Later reads: every MAJOR, MINOR and NOTE | TAKEN, one of them as a tracker row (`work/embedsmooth/a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure.md`) |

- **Executed:** both, in every round: planted changes (14 each in the first), bodies on the head and on main, random faces.
- **Coding** (blind, byte 45, A = R2): **8 bilateral**, **4 unilateral to R2** (1 MINOR, 3 NOTE) and **3 unilateral to R1** (1 MINOR, 2 NOTE). Style is counted apart: 5 shared, 6 to R2 alone, 8 to R1 alone.
- **Tally candidates:** none. Two shared findings differ in severity, MAJOR by R2 and MINOR by R1.
- **Reports kept:** `analysis/opus-first/oneround-corner-readings`, under `analysis/opus-first/oneround/corner-readings/` (A, B, coding, draw). The later reads are on `oneround/review-corner-readings-fcaa1dbd` (R1) and `oneround/review-corner-readings-a7a956b5` (R2).

## Time

| Phase | Wall clock |
|---|---|
| Implementation | 2026-12-18 19:28Z to 2026-12-24 10:56Z, with account outages in it that are not subtracted |
| R1 | 168 min (11:28 to 14:16Z) |
| R2 | 81 min (11:28 to 12:49Z) |
| First fix pass | 2026-12-24 14:18Z to 2026-12-26 13:12Z, an outage in it |
| Later fixes and reads | 2026-12-26 13:12Z to 2026-12-27 LANDED |
| Dispatch of the pair to merge | 2026-12-24 11:07Z to 2026-12-27 LANDED |

Both reviewers waited 21 minutes for the account's limit on running sessions before they started.

## Tokens

As each session reports them. A session's count runs over all its rounds.

| Phase | Output | Cache read | Cache write | Uncached input |
|---|---|---|---|---|
| Implementation, to 14:20Z on 2026-12-24 | 789,630 | 235,258,887 | 2,671,591 | missing |
| R1, first round | 128,685 | 27,320,480 | 533,584 | 9,705 |
| R2, first round | 82,768 | 21,181,516 | 375,303 | 1,890 |
| Fix passes | FIXTOKENS | | | |
| R1, the later reads together | 417,052 | 80,979,137 | 6,404,665 | 41,127 |
| R2, the later reads together | 356,161 | 58,776,314 | 2,383,245 | 19,650 |

## Unusual

- **The commits of the unit's branch carry the harness's co-author trailer, which names the implementer's model.** Both reviewers saw the same history, so the exposure is alike on both sides. Neither says that it noticed.
- `B.md` differs from its report in two phrases: its rows to lift were called "R1" and "R2", which reads as a reviewer's label.
- The unit took six frozen heads. Each MAJOR after the first round was the same class in the next reader, until the claims themselves were made types that carry what was measured.
