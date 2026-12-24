# PR 10353: blinded correspondence coding

Sources: `A.md`, `B.md` and `protocol.md` (rules 5 to 7) in this directory, and nothing else. The rules point to the dual-review protocol for the BILATERAL / UNILATERAL criteria; that file was not among the sources, so the plain meaning is used: BILATERAL when both reports state the finding, at whatever severity and in whatever section.

Verdicts: **A: APPROVE-WITH-FIXES. B: APPROVE-WITH-FIXES.** Both say they found no false certificate.

## 1. Findings

Severities are the reports' own. "style" = raised only in the Style section, with no severity; "claim" = stated only under Claims, with no severity. Where one numbered finding holds several separable defects, each has a row.

| # | Finding | A severity | B severity | A how | B how | Coding |
|---|---|---|---|---|---|---|
| 1 | The tie/gate row in `quadric/rows.rs` says "Red for each condition dropped", but several dropped conditions leave all 31 rows green (A MINOR 1, Style Q2/Q3; B MINOR 1) | MINOR | MINOR | DEM | DEM | BILATERAL |
| 2 | `injective.rs` module docs' separator list (about :37-47) omits the closing crease (A MINOR 2; B MINOR 2) | MINOR | MINOR | INSP | INSP | BILATERAL |
| 3 | `InjectiveRead::EndDepth` docs still say "beside a tangent edge", though `predicate-dimension-audit.md` was updated (A MINOR 2; B MINOR 2) | MINOR | MINOR | INSP | INSP | BILATERAL |
| 4 | `departure`'s "one place they are listed" separator list (`injective.rs:23294`) omits `closing_crease` (A MINOR 2, Style Q4/Q5) | MINOR | - | INSP | - | UNILATERAL A |
| 5 | `quadric.rs:1-3` header names only `second_order_edge` at a tangent edge (B MINOR 2) | - | MINOR | - | INSP | UNILATERAL B |
| 6 | "What it does not read" is incomplete: curved crease, vertex-only cell or second shared edge, neither end the vertex; no tracker row covers them (A MINOR 3, Style Q6) | MINOR | - | INSP | - | UNILATERAL A |
| 7 | The end reader narrowed: `second_order_edge` now answers `Never` where a face uses the edge twice, which the body does not disclose; reach unsure, a self-closing cusped wall (A NOTE 4; B NOTE 3) | NOTE | NOTE | INSP | INSP | BILATERAL |
| 8 | The `s >= 0` argument is over-argued: the two-uses condition is given as a reason but not needed (A NOTE 5; B Style Q2, and NOTE 3's first bullet) | NOTE | style | INSP | INSP | BILATERAL |
| 9 | README `:754` and `order_two.rs` module docs describe the rate by its size (A NOTE 6) | NOTE | - | INSP | - | UNILATERAL A |
| 10 | An unrelated `work/embedgate/a-planar-corner-...` tracker row rides along (A NOTE 7; B NOTE 6) | NOTE | NOTE | INSP | INSP | BILATERAL |
| 11 | `between_splines` changed its answer for a mixed pair from `Undecided` to `Never`; likely unreachable (B NOTE 4) | - | NOTE | - | INSP | UNILATERAL B |
| 12 | "Asked last" is not literal: `arc_pencil` runs after, but needs carriers splines lack, so nothing is lost (A claim 6; B NOTE 5) | claim | NOTE | INSP | INSP | BILATERAL |
| 13 | The body's "Not traced" item can be mostly closed: reading the rate by its size alone refuses the new sweep body on budget (B NOTE 7) | - | NOTE | - | DEM | UNILATERAL B |
| 14 | `lone_side_on` sits in a second `impl Zero` block just after the first (A Style Q1; B Style Q7) | style | style | INSP | INSP | BILATERAL |
| 15 | `lone_side_on` restates the `on` closure of `Zero::along` (A Style Q1) | style | - | INSP | - | UNILATERAL A |
| 16 | `closing_crease` finds the rim, then `both_sides` searches the same edges again (A Style Q1) | style | - | INSP | - | UNILATERAL A |
| 17 | `both_sides` duplicates `seam` (`injective.rs:7129`) (B Style Q1) | - | style | - | INSP | UNILATERAL B |
| 18 | `Beside::middle` added, but `common`'s `stops` still computes the same middle (A Style Q1) | style | - | INSP | - | UNILATERAL A |
| 19 | `closed(rim)` and `quadric::closed(...)` mean different things in one function (A Style Q7) | style | - | INSP | - | UNILATERAL A |
| 20 | `off` holds the bend's side as `toward: f64`, then turns it back into a `Sign` (A Style Q7) | style | - | INSP | - | UNILATERAL A |
| 21 | `parted` and `closed` share a skeleton; the `[from_x, from_y]` pair threads through three functions (B Style Q1) | - | style | - | INSP | UNILATERAL B |
| 22 | `closing_crease` returns `bool`, not `EndRead`, so a pair that fails at the vertex splits to the budget (B Style Q7) | - | style | - | INSP | UNILATERAL B |
| 23 | Three more helpers go into the very large `injective.rs` rather than `quadric.rs` (B Style Q8) | - | style | - | INSP | UNILATERAL B |

Close calls:

- **Row 1, the surviving mutants.** Both: tie at any vertex; tie to an edge of another face; `y`'s cell not asked; `!closed(rim)` dropped; `lone_side_on` weakened (A drops two of its conditions one at a time, B replaces it by `true`). A only: more than one edge in `classes`; the `Nurbs` check. B only: the crease accepted as `y`'s tied edge; `y`'s two uses not asked.
- **Rows 6 and 22** touch: A also notes that its unread shapes split and can spend the pair budget. A does not criticise the return type and B does not list the shapes, so they are kept apart.
- **Row 13:** A also ran the body with the arm off and got the same budget refusal, but did not report the rate-by-size run on it.
- **Row 22** is INSP for the finding; B cites its arm-off run (DEM) for the cost.
- **Not coded as a finding:** A reports five red topo tests, all also red on the merge base.

## 2. Contradictions

1. **Whether the PR body mentions the unrelated tracker row (row 10).** A: the body mentions it "only as 'a tracker row'". B: "The body does not mention it." Direct, on a point of fact.
2. **Whether the body's mutant table holds in full (row 1).** A: its guards go red "apart from the gap in MINOR 1", and "a crease and nothing else" is red only for the class, not for a second edge. B: the table "is worded more narrowly and holds". Partial: the mutant results agree, the reading of the body's wording differs.

Differences that are not contradictions: the closest approach to the depth bound (A 0.29, which A says is no test of tightness; B 0.996, "also tight") and the worst certified overlap (A 0.92 ε, B 0.84 ε) come from different random samples. A's five reds lie outside the tests B ran.

## 3. Ratings

| Rubric | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 4 | 4 |

## 4. Counts

As numbered in each report:

| | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 0 | 3 | 4 |
| B | 0 | 2 | 5 |

Rows of the table above (23): **8 bilateral** (1, 2, 3, 7, 8, 10, 12, 14), **15 unilateral**: 8 A (4, 6, 9, 15, 16, 18, 19, 20) and 7 B (5, 11, 13, 17, 21, 22, 23).

Unilateral rows by severity:

| | MAJOR | MINOR | NOTE | style |
|---|---|---|---|---|
| A | 0 | 2 (4, 6) | 1 (9) | 5 |
| B | 0 | 1 (5) | 2 (11, 13) | 4 |

Rows 4 and 5 are each part of a MINOR 2 whose other parts are bilateral. By whole numbered findings, the unilateral ones are A's MINOR 3 and NOTE 6, and B's NOTE 4 and NOTE 7. The only unilateral finding that was demonstrated is row 13 (B).
