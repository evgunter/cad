# Blind coding, pair 10176 (A against B)

"Ungraded" = raised in a claim line, rubric or aside with no severity of its own. DEMO = demonstrated by execution; INSP = by inspection.

| # | Finding | Coding | Class | A | B | Evidence |
|---|---|---|---|---|---|---|
| 1 | A reading that refuses either way, an arc beside a quarter-cylinder spline, now runs to the budget where the stall used to end it, at about six times the cost (B: and the refusal changes kind) | BILATERAL | code | NOTE (N1) | MINOR (M1) | DEMO both |
| 2 | `STALL_CUTS`' table gives 232 idle cuts for the spline-wall arc; the head reads 18 and 41 | BILATERAL | doc | MINOR (M2) | MINOR (M2) | DEMO both |
| 3 | `Pair::low` and `BELOW_ZERO_SHARE` say a low below zero comes only from the reading along the normal; the hulls give one too | BILATERAL | doc | MINOR (in M2) | MINOR (in M2; also style S9, unsure) | INSP both |
| 4 | The gap fuzz row says it goes red where the direction's length is not divided out; it stays green, and three body rows catch it | BILATERAL | test-gap / claim | MINOR (M4) | MINOR (M3) | DEMO both |
| 5 | No row sees the gap's rounding dropped, though the PR body lists it as red; its definition is not given | BILATERAL | test-gap / claim | MINOR (in M4) | MINOR (in M3) | DEMO both |
| 6 | Tracker row `a-longer-coil-may-run-…` (3,392 cuts) predates this change and needs measuring again | BILATERAL | doc | MINOR (M3) | NOTE | INSP both (A infers from 58 cuts at another door) |
| 7 | The head has one hosted check, `merge ref`; the gate is the author's local run | BILATERAL | claim | NOTE (N2) | MINOR (M4) | INSP both |
| 8 | `bend_in_the_way` returns `Option<Option<usize>>` | BILATERAL | code | style, likely | style, sure | INSP both |
| 9 | A side's bend is sampled at 0, ¼, ½, 1: uneven and unexplained | BILATERAL | code | style, likely | style, unsure | INSP both |
| 10 | Bare numbers that choose: the ¼ of the lack, the five samples (B adds `1e-12` and `NEAREST_STEPS`' "under ten") | BILATERAL | code | style, likely (in S3) | style, likely | INSP both |
| 11 | The hull gap is computed again for the pair `place` has just read | BILATERAL | code | style, likely | style, likely | INSP both |
| 12 | The module page does not say that beside a spline the distance is read before the cell is placed; only a code comment does | BILATERAL | doc | style, unsure | ungraded (claim 11) | INSP both |
| 13 | The bend cut does not ask which way a bend points: it halves an arc whose bend takes nothing from the gap, never the cell that blocks, and readings the parent decides become undecided | UNILATERAL A | code | MINOR (M1) | - (says none was lost) | DEMO |
| 14 | Other stale stall texts: 46 for the coil springs, "the margin is thin", `:1396`'s "240 in place of 232"; more are likely | UNILATERAL A | doc | MINOR (in M2; also style S7, likely) | - | DEMO (46 by a different door; `:1396` INSP) |
| 15 | Tracker row `an-undecided-cells-station-…` is met by this PR's rows and can close | UNILATERAL A | doc | MINOR (in M3) | - | DEMO |
| 16 | All six new rows are in the slow set, so a later PR to `part_distance.rs` alone does not run them | UNILATERAL A | test-gap | NOTE (N3) | - | INSP |
| 17 | No row has a bend across the gap | UNILATERAL A | test-gap | ungraded (rubric) | - | INSP |
| 18 | `nearest_apart` is a second solver for what `geom_core`'s `min_norm_point` already does | UNILATERAL A | code | style, sure | - | INSP |
| 19 | The comment at `:1515` that argues for the cut rule holds only for the bend along the gap, and does not say so | UNILATERAL A | doc | style, sure | - | INSP |
| 20 | `Rc<(Hull, Vec<Point3<f64>>)>` is two named things in a tuple | UNILATERAL A | code | style, likely | - | INSP |
| 21 | The PR's own table has 2.1 s for `spring`, over the brief's bar of a second, and does not call it out | UNILATERAL A | claim | ungraded (spec deviation) | - | INSP |
| 22 | Two readings that now clear do so 51 cuts short of the budget, one 42 idle cuts short of the stall | UNILATERAL B | code | - | MINOR (in M1) | DEMO |
| 23 | An arc a micron inside a spline cylinder is refused on both trees | UNILATERAL B | code | - | ungraded (aside in M1, "not a regression") | DEMO |
| 24 | The stall's share is now measured on an overlap whose direction changes from cut to cut | UNILATERAL B | code | - | MINOR (in M2; also style S9, unsure) | INSP; no wrong stall seen |
| 25 | `piece_off_cell`'s `is_certified()` can be removed with every row green | UNILATERAL B | test-gap | - | MINOR (in M3) | DEMO |
| 26 | "One row … did not finish in 20 minutes" is not named, nor said to be so on main | UNILATERAL B | claim | - | MINOR (in M4) | INSP |
| 27 | Every body row is developable, and the fuzz is one Bezier patch | UNILATERAL B | test-gap | - | MINOR (M5) | INSP (its added probes pass) |
| 28 | The brief's "piece's error left out of its cover" has no referent | UNILATERAL B | claim (brief) | - (lists it as not planted) | NOTE | INSP |
| 29 | `Hull::support`'s `Chart` arm drops the decoration, and piece covers now pass through it | UNILATERAL B | code | - | NOTE, unsure | INSP |
| 30 | Two choosers of a direction for one `support_gap`: `nearest_apart` and `support_separation` | UNILATERAL B | code | - | style, sure | INSP |
| 31 | `halves` returns the later half first and `of_piece` puts them back | UNILATERAL B | code | - | style, sure | INSP |
| 32 | `Piece::hull`'s `None` is a fact of the face, kept on every piece | UNILATERAL B | code | - | style, likely | INSP |
| 33 | Two makers of `Piece::hull` | UNILATERAL B | code | - | style, likely | INSP |
| 34 | The fuzz `continue`s on `None` and counts nothing, so it would pass if `off_cell` never answered | UNILATERAL B | test-gap | - | style, sure | INSP |
| 35 | `off_cell`'s doc leaves out three cases of `None` | UNILATERAL B | doc | - | style, sure | INSP |
| 36 | The body's timing tables rest on a scratch tree not in the repo | UNILATERAL B | claim | - | style, likely | INSP |
| 37 | "Not looked for outside `clearance`" is disclosed and not scheduled | UNILATERAL B | claim | - | style, likely (in S12) | INSP |
| 38 | "The cells" paragraph is 32 lines in one block | UNILATERAL B | doc | - | style, sure | INSP |
| 39 | `cut_of`'s doc argues for the rule at twice the length of stating it | UNILATERAL B | doc | - | style, unsure | INSP |

## The two M1s: two defects (1 and 13)

A's M1 is row 13. B's M1 is row 1, and its match in A is **N1**, not M1.
- **What goes wrong.** A's M1: a verdict the parent reaches is lost (clear in 7 to 38 cuts, then undecided). B's M1: a reading refused on both trees costs more and is refused under another name; where B's verdicts move, they are gained.
- **Fixture.** A's arc lies in the tangent plane of a nearly flat twisted face, so it bends across the gap. B's is concentric with a cylinder, so it bends along the gap. (The second half is this coder's reading of the geometry; B does not say it.)
- **Cause and repair.** A isolates the cut rule: with the hull reading on and no bend cut, its cases clear in 2 to 5 cuts. The repair is to ask the bend's direction, which would by that geometry still cut B's arcs. B names no function and no cause beyond "the stall no longer ends them"; its parent has all three changes off, so it does not show which one is at fault.
- **A holds them apart itself**: its N1 is a quarter-wall arc refused at the budget, 3.8 s against 0.6 s at the stall. B has 6.1 s against 1.0 s.
- **What they share**: both falsify "costs nothing elsewhere" (claim 6), and in both a piece is cut without the search ending. Coded by claim they would be one row, bilateral at MINOR.
- **What would overturn this**: B's arcs run with the bend cut alone off. If the cost goes away there, the two share a rule, though not yet a repair.

## Judgement calls
- **1 is bilateral on a short note.** A's N1 gives the budget against the stall and does not remark on the change of refusal kind. If that is held to be B's real point, B's M1 is unilateral at MINOR and A's N1 is a unilateral NOTE.
- **B's M1 is split into 1, 22 and 23**; **A's M2 into 2, 3 and 14, B's into 2, 3 and 24**; **A's M3 into 6 and 15**; **A's M4 into 4 and 5, B's M3 into 4, 5 and 25**; **B's M4 into 7 and 26**.
- **14 could be folded into 2**: one table and one cause. Kept apart because B names only the 232 entry.
- **3 and 24 are kept apart**: a doc that is wrong, against a doubt whether the share rule still means what it did. A's "the stall count's meaning is not kept" is about idle cuts under 13, not the share.
- **17 is the test-gap side of 13**, and is not 27: B asks for doubly curved faces, A for a bend across the gap. B's own saddle probe uses a line, which has no bend, so it would not meet 13.
- **19 is the text side of 13.** By (c) it would dedup into it.
- **18 and 30 are kept apart.** Both say `nearest_apart` repeats something, but name different functions with different repairs.
- **20 and 32 are kept apart**: one type, but the tuple against the `Option`.
- **19 and 39 are kept apart**: one doc comment, wrong against long.
- **Not coded**: what either only says it did not test (the teapot, the rest ask), B's note on whose rounding is held, and A's spec deviation that repeats its M1.

## Counts

| | Total | MAJOR | MINOR | NOTE | style | ungraded |
|---|---|---|---|---|---|---|
| Bilateral | 12 | 0 | 7 | 0 | 5 | 0 |
| Unilateral to A | 9 | 0 | 3 | 1 | 3 | 2 |
| Unilateral to B | 18 | 0 | 5 | 2 | 10 | 1 |

39 findings. Bilaterals are counted at the higher severity given. Rows 1 and 7 are NOTE (A) against MINOR (B); 6 is MINOR (A) against NOTE (B); 12 is style against ungraded; the rest agree.

## Tally candidates

**None qualifies.** Neither review raised a MAJOR, so every finding fails (a). Narrow misses:
- **13 (A's M1)**: unilateral, code, demonstrated by measured lost verdicts. Fails (a) on severity alone: A says it found no ordinary body that meets it, "so by the brief's bar it is not a MAJOR". It is also the one finding the other review's text denies.
- **25 (B, in M3)**: unilateral, test-gap, surviving mutant. Fails (a); and no row is shown turning it red, so (d) is doubtful.
- **22 (B, in M1)**: unilateral, code, measured. Fails (a).
- **16, 17, 27, 34**: unilateral, test-gap. Fail (a), and (d) as by inspection.

(e): neither report records an interruption or truncation. Both emulate the parent by switches and neither built main. Whether the two methods matched (item 4) is not in the reports, so that half of (e) is unchecked.

## Contradictions of fact

1. **Is any decided reading lost?** A: "Readings that main and the parent decide become undecided" (twist grid, 2 of 200 rest shapes at 1e-9, 1 of 865 random). B: "No reading the parent decides was lost"; "7 readings move to Clear, 0 the other way", over 77 existing and 30 of its own. Hence claim 8, "falsified" against "held for verdicts". The samples differ, so both measurements can be right, but B's sentence in the verdict is then too wide. **Settles it**: A's first grid row (c = 1e-6, 1.1 bands, r = 0.4, ε 1e-9, at rest) on B's binary, head against `no_hull,no_bend,no_ahead`. That also tests whether the two emulated parents are the same tree.
2. **The gap read from its upper side.** A: mutant "gap from above", 5 rows red. B: "the gap's high end, and its middle, in place of its low end leave all eight rows green". A does not define its mutant; it may be B's `far_sides`, which does go red. **Settles it**: the two mutants' diffs, or B's high-end mutant on A's tree.
3. **The piece's error in its cover.** A: "not planted. These carriers are exact points, so I would expect no row to see it", which takes the term to exist. B: `piece_of` has "no error term, and none is owed". **Settles it**: reading `piece_of` (`part_distance.rs:1074`).
4. **Is the 232 stale everywhere?** A: `:1396`'s "240 cuts idle in place of 232" is stale "for the same reason". B: a 232 remains at the head, in `an_arc_on_a_wall…`'s analytic reading. They conflict only if `:1396` speaks of that reading. **Settles it**: reading `:1396` for the row it names.
5. **Apparent only: the margin.** A calls "the margin is thin" and "a part a little longer over its gap stalls" stale, since longer arcs at seven bands now clear. B finds clears 51 cuts from the budget and says "a slightly longer arc refuses". Different arcs (seven bands against 100). A sweep of length at both stand-offs would settle whether the text should go or be restated.
6. **Apparent only: cost on existing bodies.** A, no tour body slower beyond noise; B, no existing spline read with more cuts. They agree; the dearer readings are in each one's own fixtures.
7. **Apparent only: the teapot.** A read that its stops are at the band without PR 10153; B says the tracker row holds the cause not known. Neither ran it.
