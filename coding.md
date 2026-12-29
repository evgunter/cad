# Coding of reports A and B, PR 11130

D = DEMONSTRATED by a run, I = BY-INSPECTION, "-" = not raised. "unlabelled" = raised in prose with no severity.
Style items carry no D/I label in either report; coded I.

## 1. Findings

| # | Finding | A | B | Status | Class | A how | B how |
|---|---|---|---|---|---|---|---|
| 1 | Touch between a cell of A and a cell of B, both kept whole ("carried"), is neither read by the gate nor recorded: silent loss | MAJOR | MAJOR | BILATERAL | code | D | D |
| 2 | Author's rows do not check records (nor `from`, `unread`, citations); A: 11 of 13 planted faults survive; B: volumes only, unions never drawn touching | MINOR | unlabelled (in MAJOR 1, Ratings) | BILATERAL, severity differs | test gap | D | I |
| 3 | On flush draws the row accepts any refusal from the new door | MINOR | MINOR | BILATERAL | test gap | I | I |
| 4 | `from` is empty for a solid lying inside a piece. A: also for unions and cuts, undisclosed. B: the disclosed meet case only | MINOR | NOTE (in 6) | BILATERAL, severity differs | contract or API | D | I |
| 5 | No placed form of the door for the editor | NOTE | NOTE (in 6) | BILATERAL | contract or API | I | I |
| 6 | A run that leaves nothing is not published | unlabelled | NOTE (in 6) | BILATERAL, severity differs | contract or API | I | I |
| 7 | Lineage rebuilt from naming/holdings (`fates`, `unmerged`, `own`) | style | style | BILATERAL | style | I | I |
| 8 | `usize::from(read[0].is_empty())` computed twice | style | style | BILATERAL | style | I | I |
| 9 | `Runs::read` and `SolidRun::solids` are parallel vectors of one fact | style | style | BILATERAL | style | I | I |
| 10 | Cost of many mutually overlapping pieces is steep (about 9x per doubling) and undisclosed | MINOR | - (measured cost, called it held) | UNILATERAL A | doc or claim | D | - |
| 11 | `of_one_material` reads only the `he_plus` wall | NOTE | - | UNILATERAL A | code | I | - |
| 12 | One seat can become nine records | NOTE | - | UNILATERAL A | code | D | - |
| 13 | `t` inside two overlapping pieces: pair door refuses `Pieces`, against `[topo.one-run]`'s "comes back as it was" | NOTE | - | UNILATERAL A | doc or claim | D | - |
| 14 | No accessor to resolve a `Decided` citation; caller joins rows by offset | unlabelled | - | UNILATERAL A | contract or API | I | - |
| 15 | Cached unions found by position, `swap_remove`, `unreachable!` | style | - | UNILATERAL A | style | I | - |
| 16 | Same `bounds:` comment six times | style | - | UNILATERAL A | style | I | - |
| 17 | Module header repeats `[topo.by-solid]` | style | - | UNILATERAL A | style | I | - |
| 18 | `by_solid.rs:11` "one for each solid" contradicted by next paragraph | style | - | UNILATERAL A | style | I | - |
| 19 | Several runs record less at a divided seat than one run (vertex records missing) | - | MINOR | UNILATERAL B | code | - | D |
| 20 | CI skipped every test and lint job on the frozen head | - | NOTE | UNILATERAL B | doc or claim | - | D (status lookup, not a code run) |
| 21 | `HeldPierceUnbuilt` also arises with operands in general position to each other; the row cannot draw that class | - | NOTE | UNILATERAL B | test gap | - | D |
| 22 | No n-ary form (one tool only) | - | NOTE (in 6) | UNILATERAL B | contract or API | - | I |
| 23 | `SolidRuns` discards the gate's `overlaps`, `undecided`, `descent` | - | NOTE (in 6) | UNILATERAL B | contract or API | - | I |
| 24 | `census_cell_solid` not public; caller rebuilds cell to solid | - | unlabelled | UNILATERAL B | contract or API | - | I |
| 25 | Union fast path and groups give different records, and the caller cannot tell which ran | - | style (also unlabelled) | UNILATERAL B | contract or API | - | I |
| 26 | Union of resting pieces often refuses `TouchesItself` | - | unlabelled | UNILATERAL B | contract or API | - | D (60 unions, in NOTE 5) |
| 27 | `MadeCells::of_runs` repurposes `descent` against its doc | - | style | UNILATERAL B | style | - | I |
| 28 | `held`: local `own` says the opposite of its value | - | style | UNILATERAL B | style | - | I |
| 29 | `assembled` carves and finishes each part a second time | - | style | UNILATERAL B | style | - | I |
| 30 | `Side::of` computes `loose` for a cut's tool, never read | - | style | UNILATERAL B | style | - | I |
| 31 | `Side::overlap` reads as a predicate but refuses | - | style | UNILATERAL B | style | - | I |
| 32 | `of_one_material`: long argument, untested fallbacks to `true` | - | style | UNILATERAL B | style | - | I |
| 33 | PR body stale ("stacked on #11316", faults planted before last merges) | - | style | UNILATERAL B | doc or claim | - | I |

**Merged**
- Into 1: A's style items on `made.rs:66` and on "read once, by the gate"; A's `∩` scene; A's claims 1, 3, 4, 11, 13; B's style 1 (`Reaching` comment), its trial-union account, its claims 4 and 13.
- Into 2: A's "undecided pair is untested"; B's "why the suite misses it" and "flush union never run".
- Into 3: B's style 3, and its remark that `FLUSH_REFUSALS` grew.
- Into 4: A's remark that `runs[..].solids` cannot say which target.
- Into 19: B's claim 2 ("in every respect" falsified for records).
- Into 25: B's style 10 and its fast-path ergonomics remark.

**Split:** B's NOTE 6 into rows 4, 5, 6, 22, 23.
**Not counted:** claim verdicts with no defect, coverage disclaimers, and observed refusals not raised as faults (A claim 8's `EdgeInFace` to `LineWedges`, A claim 11's list, B NOTE 5's list apart from row 26).

## 2. Tally candidates (UNILATERAL, MAJOR, code / test gap / contract or API, DEMONSTRATED)

**None.** The only MAJOR in either report is row 1, which is bilateral.

## 3. Counts

- Distinct: 33.
- Bilateral: 9 (1 MAJOR/MAJOR, 1 MINOR/MINOR, 1 NOTE/NOTE, 3 style/style, 3 with different severity).
- Unilateral A: 9 (0 MAJOR, 1 MINOR, 3 NOTE, 1 unlabelled, 4 style).
- Unilateral B: 15 (0 MAJOR, 1 MINOR, 4 NOTE, 2 unlabelled, 8 raised as style, of which rows 25 and 33 are classed otherwise).
- Bilateral with different severity: 3 (rows 2, 4, 6), all labelled against lower or unlabelled; none involves a MAJOR.

## 4. Unsure

- **Row 1, the `∩` half (this and the next item are the only choices that can change the tally).** A demonstrates the loss for `∩` too (one hand-built scene); B says made-cell reading held for meets and found no silent record in any cut or meet. Coded once, because both name the same cause (`assembled` marks both operands' cells carried, so no one reads the pair). If `∩` were a separate defect it would be UNILATERAL A, MAJOR, code, DEMONSTRATED: **one candidate for A**.
- **Row 1, B's second cause** (`Groups::of` discards the trial union's records): same defect, same fix target. Split, it would be B's only; A does not mention it: **one candidate for B**. B itself presents it as half of one cause, so not split.
- **Row 2:** B only remarks on this in prose and ran no faults. Alternative: UNILATERAL A, MINOR. No tally change.
- **Row 4:** B repeats only the disclosed meet case and finds no fault in the disclosure. Alternative: UNILATERAL A, MINOR (doc or claim). No tally change.
- **Row 10:** the reports disagree: B found no blow-up at 12 pieces with 1 or 6 overlapping pairs, A measured all pieces overlapping. B raised no finding. No tally change.
- **Rows 12 and 19:** both concern records at a divided seat, but one says many and the other says too few across runs. Kept apart. No tally change.
- **Row 20:** A says in passing that there is no hosted run to look up. Alternative: BILATERAL. No tally change.
