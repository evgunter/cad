# Rim-rule probe

**The rule as worded cures nothing in shape 6. A wider form cures all of it: a finished edge and an edge of a lost region are one place where both lie along the same member edge, *any* member's, and their extents meet.** Every upright order then has the right table, B's second fault included, and none refuses. The price is typed refusals where a slight tilt puts an offset in band.

1. **Counts.** B is right, and `report-n.md` now says so at its top: N+ is wrong in 80, 80 and 60 orders, 220 of 320. By hand: `a`'s top is lost under `m` up to x = 0, and the kept top just past x = 0 (held by `c`) starts there; the same loss also borders the piece beyond `t`. So `m`'s wall x = 0 divides, and the table that lacks it is wrong.

2. **The rule, in four readings on N+** (orders right / refused / wrong):

| | N+ | as worded | rims of the faces each side holds | rims of members present at the loss | **rims of any member** |
|---|---|---|---|---|---|
| shape 6 upright, level (320) | 100/0/220 | 100/0/220 | 280/0/40 | not run | **320/0/0** |
| the same, tops 0.3 eps apart (302) | 88/0/214 | 88/0/214 | 268/0/34 | not run | **302/0/0** |
| shape X (item 5), tops 0.3 eps apart (320) | 100/0/220 | not run | 280/0/40 | 280/0/40 | **320/0/0** |
| shapes 1 to 5 (1710) | 1710/0/0 | not run | 1490/220/0 | 1490/220/0 | **1490/220/0** |

   - **Why the wording fails.** When `m` joins `a`, the lost top's edge on x = 0 is a *section* edge laid along `a`'s rim, with no record of that rim. The finished edge there is a section edge too, so descent finds no rim on either. `group_member_edges` finds none for the finished edge: it wants a face of one member on both sides, and `c`'s end wall is gone. (I did not build that reading for the lost edge; the finished edge alone already fails.) The working forms measure each edge against the member edges.
   - **The 220 refusals** are all in shape 5 at 3, 1 and 0.3 degrees, only in some orders. Main's naming already refuses every one of them today, so no build is lost.
   - **Leaning sample of shape 6** (592 orders that reach a face): one table per shape in all shapes but one (N+: 14 shapes split). That one, 0.3 degrees at -30 eps, differs 6 to 4 on whether `s` is linked, as N∪R did. 16 orders refuse, 12 of which main builds. In 38 further orders it differs from the regions, and there the *regions* are wrong: they drop `m`'s own wall, because the tilt turns 0.3 eps of height into 17 to 57 eps along the top.
   - **`emit_union_borders` watched:** the wide rule equals N+ on every one of the 1034 faces read. Rows pass as on main (36 of 37; the red one is the silhouette with my added fourth order, which main names wrongly and N+ cures). Curved edges are skipped by the rule, so nothing is shown for them.

3. **The second fault: B has the place right, the cure wrong.** It is the slant's lost region at the vertical line x = y = 0. When `a` lands against `c`'s end wall, the old edge there dies *before* the zip and a section edge is minted in its place with no parent. The zip pairs that section edge with `a`'s, so `edge_merges` never names the old edge. Read with parents and joins, the pairs changed no order of any shape. Rims of any member cure it (`c`'s upright corner edge lies there).

4. **Rows.** No judgement states an edge along an edge. In the pairs I printed (shapes 5 and 6) each overlap of rims has *end* rows (`OnCarrier`, end on end or on edge) and face rows, from which a straight overlap follows; a curved one does not. **But that is not the gap:** wherever the rims of held faces decided a border, both edges lay along the *same* member edge, and no judged pair was needed. The missing row is the *step's*: which operand edge a section edge was laid along. With it both faults should be readable by identity; I have not built that (`likely`).

5. **A shape that breaks the narrower rule: X (`Xpast…`).** Shape 6 with `c` running on past the corner to y = 2. The slant's lost region then ends in the middle of `c`'s wall, on a crossing of two faces and on no rim of any member present. `a` arrives later with its corner exactly there and replaces the edge. Rims of members present at the loss: 40 of 80 wrong at touch 0. Any member: right, since `a`'s own corner edge lies there. I found no planar shape that breaks the wide form: to replace the edge, the late member has to end on it, and so brings a rim.

**Recommendation.** Keep N+ as unit 1. For unit 2, do not write the rule as "a member edge the region's boundary holds". Ask first for the step's row (section edge, operand edge it was laid along) in the kernel, and read both faults by descent through it. The wide measured rule is the fallback: right wherever it answers, but it refuses by order in band. Pin shapes 6 and X, all orders, to the regions' table.

**Limits.** Planes and straight edges only; nothing published through this rule, only read beside main's. Leaning is a sample (8 of 41 shards). Not run: `topo`'s set, the slow union rows. Patch: `probe-rim.patch` (applies to main at `0ac14118f`, holds the R, M and N probes; column `flu` is the wide rule, `rim` held faces, `all` members present). Logs and scripts: `rim/` (`cmp.py`, `right.py`, `wrong.py`; `literal/` is the rule as worded, `one/` the held faces).
