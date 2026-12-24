# N probe

**Correction (rim probe): "wrong" for shape 6 below was counted against the commonest table, which is the wrong one. Against the table right by hand, main, N and N+ are wrong in 220 of the 320 upright level orders, not 130: 80 of 120 at each of ±30 eps and 60 of the 80 that build at 0. N∪R is right in all 320.**

**N passes everything asked for in shapes 1 to 5, but it is not the final design. Shape 6 exposed a plain, exact shape, with no bands involved, where N names wrongly and silently in 40 of 120 orders (50 of the 80 that build, with the touch exactly on the rim).**

- **N**: main's joined fold; borders from the steps' discards by lineage, confirmed by extent only past a joined edge; links by region.
- **N+**: the extent is asked at *every* ancestor, joined or not. **N∪R**: N+ plus any border the regions show by value.
- The extent reads the stretch's two end points, noted before the step's zip and join (no point was ever missing). Over a length >= K eps counts, <= eps does not, between refuses if it changes a wall.

| orders on one right table / wrong / refused by the reader | main | N | N+ | N∪R |
|---|---|---|---|---|
| shapes 1 to 5, the 1710 orders that reach the faces | many wrong | 1710/0/0 | 1710/0/0 | 1550/0/**160** |
| shape 6, tops side by side, wall upright, 0 and ±30 eps, tops exactly level (320) | 190/130/0 | 190/**130**/0 | 190/**130**/0 | 320/0/0 |
| shape 6, tops overlapping, all leans (sample: 417) | 326/91/0 | 414/**3**/0 | 414/**3**/0 | 388/**3**/**26** |
| shape 6, tops side by side, leaning at 3, 1, 0.3 deg (sample: 113) | 78/35/0 | 84/**29**/0 | 84/**29**/0 | 107/**6**/0 |

Shapes 1 to 5 are compared with the tables judged by hand earlier; for shape 6, "wrong" counts orders off the commonest table. Shape 4 at ±3 eps reaches no face (96 orders).

1. **The joined end, attacked: N holds.** `beside`, near half and near5 (half its orders), with the obstacle's end at either removed vertex, at 0, ±0.3, ±30 eps: one table in every order that builds. At ±3 eps the *kernel* refuses in every order, so no extent was ever in band. An edge joined twice (24 orders, 22 variants) also holds. Main alone is wrong in many of these. With the diamond's tip at the vertex the kernel's fold step refuses in some orders only (8 of 24, near half); that is main's, before any divider is read.
2. **Shape 6 (one fifth of the orders for the leaning variants), two findings:**
   - **A border nobody records.** `m` covers `a`'s top up to `a`'s end; `c` arrives later and its top meets `m`'s wall there. The lost region and `c`'s piece are never in one step, so no stretch exists and `m`'s wall is dropped. Main has the same fault. Order `m` before `c` gives it, `a, c, m` does not; the union builds and publishes. Reading borders by region as well cures it, but then in-band borders refuse in some orders only: 160 in shape 5 (all where main's naming refuses anyway) and 26 in shape 6 (15 where main builds).
   - **The link gap A and B predicted is real**, at -30 eps with one of the two leans (3 variants, 9 orders). In the pair I opened with the tops overlapping, the bodies differ: a 30 eps edge exists in one and is closed in the other, so each table fits its body. With the tops side by side the piece has one corner where both walls meet, while the lost regions end 30 eps apart: a misread link.
3. **The border with no join** (`a-direct-operands-own-split-lineage…`): its planar witness is the silhouette row's fourth order. N keeps the wrong z 2.5 wall; **N+ cures it**, and gives the table of the other three orders.
4. **Rows.** `emit_union_borders` watched: differences are only the two pinned wrong tables and that fourth order, N+ right in all. Published (as N∪R, not N+): 31 of 37 pass; red are the 2 pinned and 4 curved. Slow union rows published: 515 run, 19 red = main's 5, those 6, and 8 more, each stopped by "not a plane". **No red of another kind.** Left out for time: `every_union_decides_alike…`, `a_member_order_moves_no_name`.

## What is still needed
- **Curved carriers:** a touch test on the carrier (planes only here) and an extent in the edge's own parameter instead of along a chord. One curved row already refuses under N+ for the second reason.
- **Intersect and subtract:** intersect ran in the silhouette row and is right there. Subtract needs the tool's faces read turned; the scratch code does that, but nothing measured it.
- **`split_corner`:** the same two readings, with the corner's faces as parent and the edges at each copy as boundary; I did not build it.

## Which form the measurements favour
A's: the extent worked because the end points were noted before the join deleted them, which is what a point on `EdgeJoin` keeps. But no form tied to joins, A's or B's mark, reaches the silhouette (a split, no join) or the late member's border, so the ends belong on **every discard's stretch**.

**Recommendation:** N+ is a clear gain over main on every shape here, but do not ratify it as complete. The open question is how a border is recorded when the piece arrives after the loss; I would look for an identity (`m`'s wall is known when `c`'s edge lands on it) before accepting N∪R's order-dependent refusals.
Patch: `probe-n.patch` (includes R's and M's), logs in `n/`; nothing committed.
