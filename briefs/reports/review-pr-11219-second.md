SECOND LOOK AT PR 11219

Head cd459dea9b4. New rows: `scalar/review-a-corner-on-record` at 3ba94350fc (fast-forwarded to your head, two rows added, no trailers).

# Verdict: NOT-MERGEABLE-AS-IS, for finding 1
The mend does what it set out to do: findings 1 and 3 of the first review are closed. What is left is a second way through, older than the mend, that I missed the first time.

# Findings
**1. MAJOR, DEMONSTRATED, sure. A wall can touch the plate a second time, off the record, and be sound.** (Sent earlier.)
- A prism on a plain degree-5 rim leaves its recorded corner at x = −1, rises 12 cm, is within a zero of the plate from x = .489 to .495 (least −.16 zeros), then rises to 6 cm. `Ok` with one corner on record, at all three ε (one file each); `4f954cdc` passes the 1e-9 file too.
- Cause: the High way of `Cell::least` reads a Zero coefficient as nought. Heights (11.5, −.95 ×4, 11.5) zeros pass with the middle at −.17 and no end near.
- Random curves: 98 of about 41,000 that cleared rise past 10 zeros and come back into the band.
- **A correction to my message:** degree 5 is what a cell with two *smooth* sides takes. A cell with an *end* does it lower: degree 4 passed at reading level, 36 zeros up and back to −.89.
- Red rows: `stands_on_rows::a_flat_foot_between_two_high_ends_is_no_clear` at three ε; step-import `a_rim_that_comes_back_to_the_plate_is_never_sound` at 1e-9 (it stands down elsewhere). The new `tier_gate` entry passes.

**2. MAJOR for the rows, DEMONSTRATED, sure. Three of the six rows of `a_wall_stands_on_a_plane_by_its_least_points.rs` are red, at all three ε.**
- `a_round_wall_is_read_along_its_lowest_line` ("the line is on record") and `a_rings_wall_is_read_along_its_lowest_circle` ("the circle is on record"): `boundary` reads the seats first, so that their ends are on record, but not the recorded *edges*. An arc read before the level edge finds its own end off the record and refuses, so the answer hangs on the order of the edge keys. Loud. With the edge's two ends on record as well, both rows pass.
- `a_spline_wall_is_read_inside_and_along_its_edges`: the fixture is not what it says. The loft splits each arc in two, so `tube(false)`, turned by π/3, has an edge on its lowest line at 1.0, as the keel has: 2 walls fall, not 1. Turned by π/6 the line is inside a wall and the row passes.

**3. NOTE, DEMONSTRATED, sure; main does the same.** A corner line of a bar lying on the plate is first asked for as an edge. Once its two ends are on record it is no longer missed, and the body is `Ok` without it. Planar walls only; not this PR's.

# What you asked
1. **`rises` and `climb`: the one allowance holds.** 115,000 random curves (degree 1–6, 1 to 30 cells, any knot multiplicity, weights down to 1e-4) and 14,000 charts, over three ε: about 41,000 and 5,600 clear. None is lower than what `rises` returns, and none is more than one zero below its lowest end or the plane. Deepest: .947 zeros for curves, .127 for charts, so the charts press the bound only weakly. I found no chain in which two cells spend an allowance, and by reading there is none: a strictly passed cell holds no least point, and the last way goes back to an end within its own cell. `polynomial_chain_dip` (10 to 1000 cells) and `rational_dip` are all refused now. The level edge on record I took as known.
2. **The bodies.** The rational prism is refused at 1e-9 and 1.37e-12, and stands down at 1e-6. The corrected bars, the ball, the dips and the posts pass at all three ε. The spline and skinned rows of that file I did not run.
3. **`held_on`: held.** Seven bars whose walls share an edge with a tangent neighbour; I dropped each record in turn and tried each alone. No unsound body passed. One that main calls sound (a second round wall going below beside the joint) is refused here. A sound bar on a round hump and a corner line still leaves 4 findings (2 on main): its round wall touches inside, along a line that nothing can record. By reading: the neighbour's touches with the plane are the tangent set itself, so an edge or an end lent from it lends no other touch.
4. **Mutants** against the lane's rows (with finding 2 corrected in my copy) and `stands_on_rows`.
   - *Killed now:* planar → true; sphere crests; `ruling_between`; `circle_between`; `inside_rises`; the spline edge's rise; an edge below; a level edge off the record; trough skipped, or off its cover; a vertex off the record; edge ends not read; one circle arc; rise on creases; all eight of `one_way`'s sides and corners together; `climb` without its weights, or over the greatest alone; the last way from a side that is no end; the check of the ends' height.
   - *Still survive:* cylinder and cone crests; torus crests; trough `None` passing; trough at an end off the record; `Sheet` zero; crest placement `None`; each of `one_way`'s eight alone; every chart side an `End`; the point opposite a lone one; the other circle arc; `answers_for` on an edge or on a vertex; the spindle refusal; **the fall not read against the band** (`sign(ends − fall)` → true); **`least` returned without the fall**. The last two are the one allowance itself, and no row holds it.

# Executed, and not
My tree carried the mutant switch and doors, inert when unset; finding 2 was seen in that tree, and nothing I changed touches the order of the edges. Not run: the `topo` and `sweep` suites, the spline and skinned rows, `editor-core`, `pncad`, clippy, `Sym`. `tier_gate` (6 rows) and `wild_refusals` are green at 1e-9, so the import pins are mended.
