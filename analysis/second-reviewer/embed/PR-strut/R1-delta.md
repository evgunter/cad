STRUT DELTA CLOSED — on 522e8b3354

Every item of `briefs/fix-strut.md` landed as asked, my M1 and m1–m5 are closed, and nothing regressed. Probes: `embed/strut-review-1e65e5-delta` (`4aa455b586`, not for merge).

## MAJOR / MINOR left

None in the diff.

One thing outside it must still change before merge: **the PR body is stale** (the lane says so itself). It still says "Filed, P2", "sharp on constant-speed charts" and "the module doc's concessions paragraph". It is the record of the change, so it should match the branch.

## The items

1. **review_curved: closed.**
   - My verdict probe at this head: `lb` 0.04 and 0.4, `A ∪ B` and `B ∪ A`, all four `Embedded`; the same under `sum`.
   - The P2 item is deleted and nothing cites its id any more (grep over `*.rs`, `*.md`, `*.toml`).
   - The P1 item is `closed`, `closed: 2026-12-21`, `pr: 9703`; its closing section says the unions embed under both measures and that the red pin is GREEN's. `work.py lint` is ok on the clean tree.
   - `departure_floor.rs`'s module doc now says both the strut's and review_curved's solids are embedded and that the pin is therefore red, citing GREEN's item. True.
2. **Upper end: closed.** `a_vertex_gap_is_decided_at_the_upper_end_of_its_bound` is red under `mid`, `midpartials` (R2's 3) and `lo` (R2's 8). Its premise is asserted against the true image distance.
3. **Widening: closed.** `a_two_wall_runs_vertex_gap_is_metred_over_the_cell_widened_to_the_vertex` is red under `unwidened`, and alone there.
4. **`on_vertex`'s doc: closed.** It says the upper end of the norm is what is decided, exact on a plane only, a box over-read on a curved chart, and what each caller hands as `R`. `present_walls`' entry matches the code (the cell widened to the read edge's point). The past-`R` sentence points at the new item.
5. **`rect_jet`'s doc: closed, with N1.** `an_exactly_zero_gap_under_the_whole_lines_jet_is_one_point` asserts the jet is unbounded, then one point at a zero gap and two at 1e-13.
6. **Audit row 832: closed.** It gives `‖Φ_u·Δu + Φ_v·Δv‖`, upper end decided, plus `chord_on`'s two quantities. I checked the new `_depth` row against `order_two::depth_within` (`r²/(2b)` times `metres_per_unit`): it matches. The `_bend`, `_straight` and widened `self_intersection_corner` rows I read but did not check line by line against the code.
7. **Non-empty union: closed.** The assert is in `verdicts`, so both helpers carry it, and both docs say so.
8. **Past-`R` item: filed, accurate as far as I can check.** The mechanism and "the same under the old measure" are right. The kinked-net numbers and the strut's 24-of-160 count are R2's; I did not re-measure them.
9. **One door, one name: closed.**
   - `decide(SELF_INTERSECTION_CORNER_VERTEX, …)` appears once in the file, inside `one_vertex`. `on_vertex`, `chord_on` (three uses) and the rows' `within_band` all call it.
   - The spelled-out triple appears once, in the `RectJet` alias.
   - The rectangle's jet is `jet` in `present_walls`, `leaving_edge`, `leaves_curve`, `curve_onward` and `graph_read`. The curve's is `curve_jet` in `leaving_edge`'s closure, `leaves_curve` and `graph_read`. No binding shadows the other.
   - The constant's doc covers both `on_vertex`'s and `chord_on`'s quantities.
10. **`span_rows.rs`: closed.** The history clause is gone; the doc ends at what the row checks.

The straight_through P3 is accurate: `straight_through` (`injective.rs` ≈22222) decides `l.dir × m.dir`'s norm through `interval_sign_as(…, SELF_INTERSECTION_CORNER, band)`, a sine at the linear band with no lever, and its doc says a corner read straight is left to the walk.

## Mutants, re-run (`injective::`, 760 rows, gate env, env switch)

| mutant | red |
|---|---|
| none | 0 (760/760) |
| `sum` | cylinder row, skewed row, zero-gap row; strut row red at pose 0 |
| `rootsq` | skewed row, zero-gap row |
| `diag` | 9: the skewed row and the same 8 as before |
| `noguard` | 138, the rounding row among them |
| **`mid`** | upper-end row, two-wall row; strut row still green |
| **`midpartials`** | upper-end row, two-wall row, zero-gap row |
| `lo` | both cone focal rows, upper-end row, two-wall row, zero-gap row |
| **`unwidened`** | two-wall row; strut row still green |
| `oneslant` | both cone focal rows, `rates_on_rows::the_centred_rate_holds_the_rate_on_every_term`, upper-end row |

This matches the lane's table line for line. The two that survived at `e510a51dd3` (`mid`, `unwidened`) now die on committed fast rows.

## Times and the strut

- New rows, each alone: upper-end 0.00 s, zero-gap 0.00 s, two-wall 0.03 s. All under 0.25 s.
- Strut row: 6/6 `Embedded`, 4.7 s here.

## Main not merged

Main is 77 commits ahead of the merge base `7f1103df18` and has moved 946 lines of `injective.rs`. It matters in one way only: nothing I ran covers the merged tree.
- The merge is textually clean (`git merge-tree`).
- In the merged file the site still has one `decide`, the triple one spelling, and `on_vertex` six callers; main's side of the diff adds no line touching `on_vertex`, `rect_jet` or `speeds(`. So I expect no semantic conflict with items 2, 3 or 9.
- I did not build or run the merged tree.

## NOTE

- N1. `rect_jet`'s new sentence says a reading the whole line levers "decides nothing unless what it levers is exactly zero, which it carries to zero". That is true of `on_vertex`'s interval lever, which the parenthesis names. It is not true of the depth reading: `depth_within` refuses a lever that is not finite, zero depth or not. The sentence reads as general. Doc only, `likely`.
- N2. The P1 item keeps its dated 12-20 trace section, whose last lines still say `review_curved`'s `A ∪ B` "refusal … does not move under the switch. Its cause is another", directly above the closing section that says there is no refusal. It is history under a date, but the two now sit eight lines apart. `likely`.
- N3. `review_arm_vs_reach_probes.rs`'s row doc still says those unions refuse, and its pin is still red. Both are GREEN's by the brief, and the branch now says so in two places.
- N4. The past-`R` item says `graph_read` already widens its cell "to the other edge's end where the curve stops there". I saw the widening to the vertex (≈17704) and did not trace the other case.

## Executed, as against read

Executed, on `522e8b3354` plus inert env switches (default path is the head's code), gate env, one target dir:
- `injective::` whole, unmutated and under all nine mutants;
- the three new rows alone, for time;
- the strut row plain and under `sum`, `mid`, `unwidened`;
- my review_curved verdict probe plain and under `sum`;
- `work.py lint` on the clean tree; the site, triple and shadow greps; `git merge-tree` against main and the same greps on the merged file.

Read only: the fix brief, the lane's report, the whole fix diff, `depth_within`, `straight_through`, the tracker's status vocabulary. Not run: clippy, rustdoc, fmt, `run-gates.sh`, the fast sets whole, any ε but the default, the merged tree, R2's probes.

Wall clock: about 17 minutes, of which roughly 7 were the two builds.
