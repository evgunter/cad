# M probe

**M's dividers pass shapes 1 to 5 in every order. Its late join does not pass: where separate members touch, it changes the finished body by member order.
Without the late join, one row fails: `beside`, 2 orders of 6. So the late join buys that row alone.**

M: (1) no join in a fold step except the last; (2) borders by main's `reached`, linking nothing; (3) links by region between the steps' own discards, B's form, not the judgements' fragments. A pass is the right table, as judged by hand for R, compared by script.

## Dividers, orders right / wrong (no refusal by M anywhere)

| shape | orders | main | M | M without (1) |
|---|---|---|---|---|
| 1 far half | 24 | 24/0 | 24/0 | 24/0 |
| 1 near half | 24 | 16/8 | 24/0 | 24/0 |
| 1 beside | 6 | 4/2 | 6/0 | **4/2** |
| 2 near5, far5 | 120 each | 81/39, 119/1 | 120/0 each | 120/0 each |
| 3 counterexample | 120 | 40/80 | 120/0 | 120/0 |
| 4 three at a point, 14 variants that reach faces | 24 each | 24/0 | 24/0 | 24/0 |
| 5 `area`, `edge` at 90, 3, 1, 0.3 deg | 120 each | 40/80 | 120/0 each | 120/0 each |

- Shape 4 at +-3 eps (4 more variants): the kernel's fold refuses in every order, joined or not.
- `beside` fails without (1) because `reached` follows a joined edge back to both edges it was made of, and so credits a piece with an obstacle beside the other half.
- Main's reader on the unjoined fold is still wrong on near half (4), near5 (29), far5 (1), counterexample (80) and shape 5 (80 at each angle). (1) alone repairs only `beside`.

## Shape 5 with the fold unjoined: my prediction was wrong

- **The shift is not gone.** At 0.3 deg, in the two failing orders I opened, a finished corner is off by 14.3 eps joined (57.3 at one end in `c,a,t,d,m`), and by 28.6 (`edge`) or 31.8 and 28.6 eps (`area`) unjoined. The join is not the cause. The figures fit 1/2 and 5/9 of 57.3 eps: a rim edge laid straight from a kept corner of `a` (z = 1) to one of `c` (z = 1 + 0.3 eps). That is arithmetic, not a traced call.
- M is right anyway, joined or not: its fragments are the ones really cut, and its borders are by identity.
- **Main's naming still refuses the whole union**, in 45 orders unjoined (50 joined) at each of 3, 1 and 0.3 deg; at 90 deg, none. The five regained have `c` before `d` before `m`, and `a` after `m`. The causes are as in R's report: Escalated in band, or "a side no pairwise judgement classified". No form of M touches this.

## The late join needs more than a ruling
1. **Step naming has no rule for the vertex left behind.** In 21 of shape 1's 54 orders the step refuses `NoEdgePair`. Where a corner rests on another member's edge, that vertex is also taken for a second copy of the corner. I stepped over both with scratch names (`emit_topo.rs`); the tables above depend on the first.
2. **The body then depends on member order.** `free_vertices` (`edge_join.rs`) lets the join take a recorded vertex only if no other vertex of its shell stands at that point. In main's fold two touching blocks are still separate lumps when it runs. Held back until the plate has made them one shell, it must keep the vertex. Measured: `pinch` in order [2,1,0] has 49 edges and 32 vertices, against 48 and 31; `two_pinches` 62 and 40 against 60 and 38. Every differing body has exactly as many extra valence-2 vertices. `two_pinches` passes tier 3 and its volume, so it is the same solid, not in maximal form.
   A repair would change which vertices a finished body may keep at a pinch. I have not tried one.

## `emit_union_borders` under M
Watched, not published: 35 of 37 pass. The 2 reds are the rows that pin main's wrong table (near half, beside). Of 1025 classes 980 agree with main's reader, 4 differ (near half, M right), and 41 curved ones are refused ("not a plane", planes only). `beside` is no longer a difference, since unjoined main's reader has it right too. Published: 31 pass; the 6 reds are those 2 rows and the 4 curved ones, as for R.

## Reds outside that file, late join on, main's reader publishing

- `topo` fast set: 6112 pass, 0 red. `editor-core` fast set: 3478 run, 2 red. The rows of concern are in the slow set, so I also ran the 572 `editor-core` rows whose names match union, nary, member or fold: 30 red. Together 31 different rows, 2 of them the borders rows above.
- **5 are main's own**, red on a clean checkout too: `a_slab_across_the_line…`, `a_slab_across_the_whole_face…`, `each_pip_moved_into_its_neighbour…`, `revalue_boss_union`, `revalue_boss_union_apart…`.
- **The other 24, by first message, are refusals or failed "builds" checks, nearly all "a copy of a corner held as several"** (cause 1). None is a pinned vertex count at first. With cause 1 stepped over, 7 go green and 17 stay red:

| rows | what is left |
|---|---|
| `union_pinch_member_order`: `two_pinches…` | wrong body: a pinned count, 2 vertices too many |
| same file: `a_pinch_union_builds…`, `a_pinch_union_publishes…`, `holes_touching…`, `solids_touching…`, `the_plate_against…`, `a_bridge_folded…`, `a_bridge_met…`, `a_prism_bridging…` | wrong body (1 to 3 extra vertices), which naming then refuses |
| same file: `a_prism_crossing_one_wedge…` | wrong body (1 extra), named by a different table |
| `union_member_orders_decide_alike`: `a_re_cited_record…`, `a_vertex_row…`, `every_fold_row…`, `published_row_cells…`, `the_log_is_a_function…` | wrong body (1 extra), refused |
| `split_and_shell_carry_contacts::a_sides_records…` | wrong body (1 extra), no value |
| `name_invariance::a_member_order_moves_no_name` | refuses or renames on the same scenes; its bodies were not counted |

- Going green is not safe: `coincidence_door::an_unproven_fold_row…` (6 of 12 bodies) and `a_block_over_the_wedges_junction…` (192 of 240) pass with an extra vertex.
- No red that I examined is a true refusal, one that main ought to make too.

## What I would do
**Drop (1); keep (2) and (3) on main's joined fold**, and repair `beside` in the border reading: when `reached` follows a joined edge back, keep only the part whose extent along the edge meets the piece's own. That is one-dimensional, so shape 5's sideways shift should not reach it. **It is untested**; it is the next thing to measure.

Not measured: curved faces, the rest of the `editor-core` slow set, other crates, other eps.
Files: `probe-m.patch` (1192 lines with R's probe; applies to a clean `0ac14118f`), logs in `m/`. Nothing is committed.
