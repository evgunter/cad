# Blind coding, PR 10399, reports A and B

Severity is the report's own label. "style" = raised only in that report's style section, with no severity. "in n" = part of that report's numbered finding n. Numbered findings that name several defects are split.

## 1. Findings table

| # | finding | claim | A | B | A basis | B basis | coding |
|---|---|---|---|---|---|---|---|
| 1 | Concession understated | Docs at `injective.rs:18249` and the body say nothing is conceded along the shared edge; a certified pair can meet many ε past the end (A 8.7–12.2 ε, B 12.3 ε) | MINOR (in 1) | MINOR 1 | run | run | bilateral |
| 2 | Slips conceded per face, not summed | Both arcs may slip by nearly ε each and the cut still parts the pair | MINOR 1, "MAJOR if the contract is one ε for the pair" | NOTE 6 | run | run | bilateral |
| 3 | `departure` assertions do not guard the change | `cut_corner_rows.rs:1007`, `:1053`: `certified(..) == true` passes with the edge cut off; no unit row has the refused shape | MINOR 2 | MINOR 2 | run | run | bilateral |
| 4 | Body's mutant table wrong | Breakages redden more rows than listed | MINOR 4 | MINOR 3 | run | run | bilateral |
| 5 | Stale docs, common sites | `:24132`, `:24453`, `:18132` (`Uncut`), `:18702`, and module docs `:310` (B gives `:310` in its finding 1) | MINOR 5 | MINOR 5 | inspection | inspection | bilateral |
| 6 | List named `not` | `assert!(not.is_empty())` in the body row reads as its opposite | style ("small") | style ("matters most") | inspection | inspection | bilateral |
| 7 | Unwrapped line in `cut_apart`'s doc | `:24453`–`:24454` | style | MINOR (in 5) | inspection | inspection | bilateral |
| 8 | On-edge rows not held to the grant | New rows' certificates are not checked by `held_to_the_grant`, as the vertex-alone rows' are | MINOR (in 1) | style ("matters most") | inspection | inspection | bilateral |
| 9 | `Smaller` or refuse unguarded | `cut_in_a_smaller`, `:18431`: either constant answer leaves every row green | MINOR 3 | - | run | - | A only |
| 10 | `wedges_apart` list stale | List of `Zero::Point` minters omits the new reading | MINOR (in 5) | - | inspection | - | A only |
| 11 | Header of `cut_corner_rows.rs` stale | Still says "at a vertex the pair shares alone" | MINOR (in 5) | - | inspection | - | A only |
| 12 | Bare `eprintln!` stand-down | Should use `vacuity::stood_down`, as the file does elsewhere | NOTE 6 | - | inspection | - | A only |
| 13 | Refuse became Split | A crossing pair in a 5 cm cell now splits once before refusal; no change asked | NOTE 7 | - | run | - | A only |
| 14 | Folds behave | Refused at 0, 0.5 ε, 3 ε; no defect and no change asked. B reports the same result under its claims, not as a finding | NOTE 8 | - | run | (run, under claims) | A only |
| 15 | `at_its_corner` hand-copies fields | `:5454` copies seven fields, drops `origin` unexplained, a second way to make a point presentation | style | - | inspection | - | A only |
| 16 | `alone` against `parted_at_its_vertex` | `:24499` and `:24646` look like two spellings of one step | style | - | inspection | - | A only |
| 17 | `present_cut_on_an_edge` doc too long | Longer than its body and leans on the other function's doc | style | - | inspection | - | A only |
| 18 | `own.zero` overwritten | `half` returns something briefly wrong for the line | style | - | inspection | - | A only |
| 19 | `share`/`run_params` unpinned | `:18279`: dropping it, or capping `share`, reddens none of the 23 rows | style | - | run | - | A only |
| 20 | Parted row's doc breaks mid-sentence | `cut_corner_rows.rs:1049` | style | - | inspection | - | A only |
| 21 | "Up to ε from the line's end" is loose | The cut read an arc starting 1.20 ε off; the table's "past ε: not" holds only for directions tried | - | MINOR (in 1) | - | run | B only |
| 22 | False "Red where" | `cut_corner_rows.rs:1190` stays green with the named decision removed | - | MINOR 4 | - | run | B only |
| 23 | `departure`'s numbered list stale | Gives the plane through a vertex only where the vertex is shared alone | - | MINOR (in 5) | - | inspection | B only |
| 24 | Tracker file stale | `work/embedchart/...md:88` still says the slow list has 20 s | - | MINOR (in 5) | - | inspection | B only |
| 25 | Older reading concedes far more | Straight-on arcs certify through `departure` while sharing out to 8e5 ε; not caused by the PR; asks for a tracker row | - | NOTE 7 | - | run | B only |
| 26 | `at_its_corner` recognises by exact 0.0 | Accepts any presentation whose ranges start at 0.0, so the result could depend on chart origin; a style item asks that a quadrant say it is one | - | NOTE 8 | - | inspection | B only |
| 27 | Cut depends on face order | One of 1,500 pairs gave `[true, false]` | - | NOTE 9 | - | run | B only |
| 28 | Two cut functions are the same steps | Difference should be a parameter, not two long docs | - | style | - | inspection | B only |
| 29 | `on_an_edge` has its own helpers | Own `asked` and `certified` beside `Pair`'s | - | style | - | inspection | B only |
| 30 | No on-edge row lifts a plane | Coverage gap | - | style | - | inspection | B only |
| 31 | `join2` has no follow-up | Disclosed as having no row, no follow-up named | - | style | - | inspection | B only |
| 32 | `cut_ray` passes one pair twice | To `ray_between` | - | style | - | inspection | B only |

Close calls. 15 and 26 are the same function but different defects. 17 and 28 both mention long docs; A asks about one doc's length, B about duplicated structure. Merging each would give 30 distinct, 10 bilateral, 10 A only, 10 B only.

## 2. Contradictions

Opposite or conflicting statements:

- **Mutant "curve's piece left out".** A: that line matches for the unit rows. B: it also reddens `a_partner_crossing_the_arcs_piece…`, which the body omits.
- **Effect of the edge cut on `departure`.** A: 7 slipped pairs in about 5,000 draws changed. B: all 6,750 grid pairs gave the same outcome, as did its drawn clear pairs. The samples differ, so both may be true.
- **Outcomes against the base.** A (13): a crossing pair goes from Refuse to Split. B (claim 5): "Outcomes match the base".
- **An arc 1.2 ε off.** A: one arc slipped 1.2 ε alone is refused by the cut. B: the cut read an arc starting 1.20 ε off, though it refuses others at 1.1 and 1.2 ε. The directions may differ.
- **Whether the tree states the per-face contract.** A: the tree does not state the dispatcher's contract, DESIGN's wording reads as the pair's sum, and someone should rule. B: the module docs say each is "held within ε on its own and not summed", so the matter is settled. Both agree the module docs fit what the code does.
- **Shared structure (mild).** A: the two cuts share one core, "no second copy of the geometry". B also credits the sharing, but calls the two functions the same steps written twice.

Same finding, different grade:

- 2, slips not summed: A MINOR, conditionally MAJOR; B NOTE.
- 6, `not`: A style, "small"; B style, "matters most".
- 7, unwrapped line: A style; B inside a MINOR.
- 8, not held to the grant: A inside a MINOR; B style, "matters most".

## 3. Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 3 |
| Honesty of docs and comments | 3 | 3 |

Both verdicts: APPROVE-WITH-FIXES.

## 4. Counts

- Distinct findings: 32
- Bilateral: 8
- A only: 12
- B only: 12

| own numbered findings | MAJOR | MINOR | NOTE |
|---|---|---|---|
| A | 0 (finding 1 conditionally MAJOR) | 5 | 3 |
| B | 0 | 5 | 4 |

Style bullets, not in those counts: A 8, B 6.
