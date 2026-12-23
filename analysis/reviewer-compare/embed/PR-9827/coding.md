**1. Headline.** Both reports: APPROVE-WITH-FIXES, 0 MAJOR each. 11 findings are bilateral (4 of them partial matches). A has 8 unilateral and B has 11, none above MINOR. **Tally: none.**

## 2. Bilateral findings

"D" = demonstrated by execution, "I" = by inspection, as each report states.

| # | Finding | A | B | Class | Demonstrated by |
|---|---|---|---|---|---|
| 1 | `chart_regular` asked of `R` "as grown" is unpinned (mutant survives) | MINOR 2 | M2, third bullet (MINOR); mutant 12 | test-gap | both D |
| 2 | `apart`'s copies a turn either side are pinned only by its own unit row | MINOR 3 | N3 (NOTE); mutants 11, 16, 17 | test-gap | both D. A also has a probe that goes red when a `v` copy is dropped |
| 3 | The mutant for the other edge's other runs is pinned only by a torus wedge row, not by a row of this unit's reading (partial) | MINOR 4 | mutant table row 7, no severity: "a torus wall fixture; no sphere or spline row" | test-gap | both D |
| 4 | `ruled_run` still cited in `self_intersection_proves_injectivity.rs:11025, 12028, 12243` | MINOR 6; Style Q4 sure | Style Q4, sure | doc | both I (symbol sweep) |
| 5 | The sphere corner's tracker row keeps a title the unit contradicts | claim 12, no severity | Style Q4 (`STATUS.md:766`) | doc | both I |
| 6 | Row table, its caveat and PR body disagree on the whole solids. Both measured them `Embedded` on the head, so the caveat can go | MINOR 7 | N0 (NOTE) | claim / doc | both D |
| 7 | An edge through or at the pole is refused before `shared_run`, so its "is refused here" is untrue or unpinned. The pole row stays green because another guard refuses first (partial) | NOTE 1; Style Q3 likely | M2, second bullet (MINOR) | A: doc and style; B: test-gap and doc | B D (mutants 1, 2, 13). A: method not stated for the finding; a pole probe is listed as executed |
| 8 | "ball ∪ rod → `Embedded`" is under-supported (partial). A: no recipe, true of a revolved rod only. B: no committed row, and it is the only real body named for claim 7 | NOTE 2; Style Q7 suggests the rod pair as a row | M3 (MINOR) | A: doc; B: test-gap | A D (six rod pairs, one rod solid). B: absence of the row is I; its own rod did not reach the case (D) |
| 9 | Several by-kind and by-reach spellings of "under a turn"; the by-kind premise is left in `walls_run` and `alone_run` | Style Q1, likely | Style Q1, sure | style | both I |
| 10 | `runs_on` (`injective.rs:18483`) admits every `OnShared::Both` corner on a comment's say-so | Style Q2/Q7, likely | Style Q2, likely | style | both I |
| 11 | A both-shared corner read alone does not go through the run's pole check (partial) | claim 6, no severity: never on a sphere; a cone's focal arc can be, "as on main" | N2 (NOTE): left open | code / doc | both I |

Both also say that only a `merge ref` check is visible on the head, so each verdict is conditional on CI. I count that as a process remark, not a finding.

## 3. Unilateral findings

**A only**

| Label | Severity | Finding | Class | Demonstrated |
|---|---|---|---|---|
| MINOR 1 | MINOR | The later pieces' advance in `curve_onward` is pinned by no row | test-gap | D: survives 777 rows; fuzz finds 12 wrong presentations with it removed |
| MINOR 5 | MINOR | "No row crosses near the junction, since none can be built" is false for a finite cell | claim, and test-gap | D: sphere/rod fixture |
| NOTE 3 | NOTE | `reaches_under_a_turn` refuses 2 of 600 circles that are under a turn | code (completeness) | D |
| Style Q2, sure | style | `shared_run`: one-line body under a doc of about 38 lines arguing about guards in `graph_read` | style / doc | I |
| Style Q2, unsure | style | That doc makes the reach check look like typing only, while `apart` rests on it | doc | I. Fuzz with both checks dropped stayed clean, so not falsified |
| Style Q6, likely | style | The 74-cell sampled check has no committed register; 16v1 has no schedule | claim / style | I |
| Style Q7, likely | style | The slow row costs about 3 min; the revolved rod's pair pins the same in 31 s | style | D (timing) |
| Prose, sure | style | Ragged re-wraps in three docs | style | I |

**B only**

| Label | Severity | Finding | Class | Demonstrated |
|---|---|---|---|---|
| M1 | MINOR | A spindle sheet now reads the run, and `chart_regular` has no arm for its apex | code | D at the presentation; B could not tell whether a wrong verdict follows |
| M2, first bullet | MINOR | The sphere row's "Red if `curve_onward` does not ask the advance" is false (see section 5, item 1) | test-gap | D (mutant 4) |
| N1; Style Q5 | NOTE; likely | The read edge's span continued past the vertex is under a turn by kind, not by the reach; the doc says otherwise | doc | I |
| N4 | NOTE | `chart_regular` on a sphere is strict at the pole only; a rectangle to `π/2 − 1e-9` passes, as on main | code (observation) | not stated |
| N5 | NOTE | B's own partner probe certified nothing, so it shows nothing for the positive | claim (review limit) | D (null result) |
| Style Q3, sure | style | `a_spheres_run_presents_the_faces_part_of_the_cell` samples only 4 cases of 8 points | test-gap / style | I; B notes it does go red on a flipped side |
| Style Q6, likely | style | 2 × 64 extra boxes in every `reading_in` of such a corner; filed with no priority | style (cost) | I |
| Style Q7, unsure | style | The reach is constant over a walk but computed per cell; the span guard is written in three places | style | I |
| Style Q2, unsure | style | `chart_regular`'s doc is 60 lines over a 5-line match, with a case added by assertion | style / doc | I |
| Spec deviations; claim 7 | none | Asking the read edge's reach is a new, unreported refusal on a cylinder and a cone (B calls it correct) | claim | I |
| Under the mutant table | none | Two `chord_join::torus_ring_rows` rows fail in the bare binary with no mutant; B says not this unit's | test (out of unit) | D |

## 4. Tally candidates

**None.** Rule (a) needs a unilateral finding raised as MAJOR, and neither report raised a MAJOR. The unilateral, demonstrated findings of a qualifying class are A's MINOR 1 and B's M1 and M2 (first bullet), all MINOR. A's NOTE 3 is also demonstrated and code, at NOTE. A's MINOR 5 is partly test-gap, also MINOR.

## 5. Contradictions of fact

1. **Does the sphere row go red when the cusp advance is not asked? Direct conflict, both by execution.**
   - A, mutant table, "cusp advance": "the cylinder's cusp row, `a_wedge_whose_other_arc_leaves_against_the_run_refuses_typed`, **the same sphere row**" (`a_spheres_two_shared_arcs_that_are_no_run_are_not_read`).
   - B, M2: that row "stays green with the advance not asked (my mutant 4). The far-end check refuses that fixture first"; table row 4: "**Not** the sphere row".
   - The two mutants may be implemented differently; the reports do not settle it.
2. **Claim 6 (the pole/collapse guard).** A: "**Held**, but see MINOR 2 and NOTE 1. It is asked on every both-shared run." B: "**Held on a sphere** …; **falsified for 'every chart with a collapse'** by M1". A never mentions a spindle, so this is a gap in A's coverage, not a rebuttal.
3. **Claim 11 (crossings near the junction).** A: "**Falsified as worded**: MINOR 5." B: "**Held as far as tested** … Nearly tangent partners not built." A built the case B says it did not.
4. **Claim 7, status only.** A: "**Held.** Real body above." B: "**Partly.** … no committed row names a body (M3)." The facts are compatible: A's body is its own probe.
5. **Mutant row counts, minor.** Side flipped: A "11 rows", B "12 rows". Other edge's lift off by a turn: A "11 rows"; B 12 in `u`, 3 in `v`. The filters differ (102 against 216 rows), which may explain it.

## 6. Judgement calls

- **A MINOR 1 and B M2 (first bullet) kept apart.** Both concern the advance in `curve_onward`, but A's mutant drops only the later pieces' check and B's drops the whole check and faults one row's "red if" sentence. If merged, they are one bilateral MINOR/MINOR test-gap; the tally does not change.
- **B's M2 split in three**, because its bullets match different A findings or none.
- **#3 is bilateral** on B's parenthesis in the mutant table. B did not call it a gap, nor say the wedge is one-shared.
- **#5 matched on subject.** A quotes the title as "is read by no run", B as "`ruled_run` does not claim it". I assume one tracker row.
- **#7 merges A's NOTE 1 and Style Q3 with B's bullet.** A's wider point, that rows assert only `contains("Local")`, is A's alone.
- **#8 matched on the same PR entry**, though the fixes asked for differ (a recipe against a committed row).
- **#11 matched on the same code path.** A treats it as settled, B as open.
- **A MINOR 5 is unilateral**: B only says it did not build that case.
- **A Style Q6 is unilateral**: B mentions 16v1 only as a deviation the author reported.
- **B's Style Q5 folded into N1 and M1**, and the "not reported" spec deviations into their parent findings, except the read edge's reach, which has none.
