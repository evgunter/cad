# PR 11988, review at 4e15201d4c0: decisions of the orchestrator

NOT-MERGEABLE-AS-IS, 1 MAJOR, 3 MINOR, 3 NOTE. The report is below, whole.

| Finding | Decision |
|---|---|
| M1, the arm is capped by faces whose box holds the point, and that do not hold it | TAKEN, as the lane proposes: only the faces of the sheets that `sheets_at` places the point on bound the arm, each its own sheet's. Rows: the reviewer's pose (a) in all six operations, red on 4e15201d4c0, and (b), the cone that slides along its axis, box against members. A sheet left open at the point leaves the question open; it does not go out of the bound in silence |
| M1's class, other readers of `near().holding(q)` | A search, and one sentence in the body: who else takes it for "the faces at `q`", and whether any does |
| m1, two parts with no row | TAKEN: a row in which the two faces bend apart (own arm the smaller, then the other's), and one that sees the band's zero read for its past |
| m2, `region_meeting` by the order of its operands | Checked against the merge base first. If this PR brought it: both orders answer. If it is main's, the same if it is a line or two, else a row. `meets()` in `holdings_rows.rs` gets the pose either way |
| m3, an open point search dropped where the outlines end at a limit | TAKEN: it stands there. A row at a box, with a lone vertex |
| n1, the torus's bound is one number all round | The body discloses it, and a P3 row in `work/nearcopy/` says what it costs: a near copy on the outer side of a nearly horn-shaped fillet |
| n3, the audit has no row for `BesideLine` | TAKEN, one line |
| Style: `tighter_bend`'s sentence is true at a point of the surface; it is `pub` | TAKEN, the doc says so |
| Style: `own` counted twice | TAKEN |
| Style: the doc of `within_the_bends` argues that a lost side is harmless | TAKEN: M1 shows that it is not, so the argument goes |
| Style: any `Escalated` passes for the dome and the lantern | TAKEN: the row names what it accepts |
| Style: a ladder by hand in `within_both`, which swallows aborts | TAKEN for the aborts: a face that does not walk is not a miss. `climb_any` if it then fits |
| Style: one home for "no farther than it bends" | Left; the corner's row names all the spellings |

After the fixes: my read, then a DELTA by the same reviewer on M1, m2 and m3. The elliptic-wall family on merged main, which the review left undone, is part of that delta.

---

# Review of PR 11988 at 4e15201d4c0

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, which looks like a small fix. The cure itself holds: every pose I drew under ε is mended, and I found no wrong body. The fault is in which faces bound the arm. The code takes every face whose *box* holds the point, and a cone that touches neither solid at that point can take the arm to zero.

## MAJOR

**M1. The arm is capped by faces that do not hold the point.** DEMONSTRATED, sure. `boolean/join.rs`, `within_the_bends`.

- `other.near().holding(q)` gives the faces whose padded box holds `q`. `sheets_at` then places the point in each, and `within_the_bends` does not. The doc says "of a face of `other` there".
- `min_radius_of_curvature` of a cone is the distance of the point from the cone's axis. If the axis passes through `q`, the arm is about 1e-16, and a side at a right angle reads "along".

**(a) An answer of main's is lost.**
- Pose (`probe/rv-lab-11988/src/bin/axis.rs`): a half disc `N` in a block `O`, with its flat back in the block's side. `O` also holds four cones, clear of `N` and of the block. Each axis is aimed at the middle of one of the round wall's edges.
- Main builds all six ordered operations at the right volumes.
- At this head, `O∪N`, `N∩O` and `N∖O` refuse `CoincidentShell`. The same three written the other way round (`N∪O`, `O∩N`, `O∖N`) still build.
- Aimed 1e-9 aside, the same three refuse `ShellWitnessExhausted`. Aimed 1e-6 aside, or with no cones, all six build.

**(b) A box and its member decide the question two ways, with nothing open in the question** (claim 5; `axisbox.rs`).
- One cone slides along its own axis by ±1e-5, so its box holds `q` at some members and not at others.
- Over the box, `ShellWitnessRead::Side` is answered Zero with 0 readings open inside the question, `On` is Zero, and `N∩O` and `N∖O` refuse `CoincidentShell`.
- The member at +1e-5 answers Side Negative (In) and builds `N∩O`. `N∖O` is empty there, which is right.
- *Limit of the evidence*: the whole operation has 9 readings open over the box and 6 at each member, all outside this question. So I have not shown a wholly clean box record that is wrong.

**How much it matters.**
- The final pose is contrived. The bad reading is not: in my plain "half a cone across a plate's side" family, 24 readings went from In to "along" (arms of 3e-17 to 9e-16), because the foot's centre is the middle of its diameter. The answers survived there only because another line, the arc, still read the side.
- It fails towards refusing. I saw no wrong body from it.
- The class: any reader that takes `near().holding(q)` for "the faces at q". Bounding by the faces that `sheets_at` finds to hold the point would remove both halves.

## MINOR

**m1. Two parts of the cure have no row that goes red.** DEMONSTRATED for the sweep rows, likely overall.
- Leaving `own` out of the arm, and taking the most bend for the least, each keep these four rows green: `a_ball_and_a_rod…`, `a_curved_body_moved…`, `a_copy_moved…` and `a_disc_and_its_near_copy…`. Every pose there is a body against its own copy, so both faces bend alike.
- Reading the point with the band's zero for its past is green in those four too, and in my box draws.
- I did not run topo's unit rows.

**m2. `region_meeting` now depends on the order of its operands where one face holds a lone vertex.** DEMONSTRATED, sure. (plain, lone) answers that they share area, and (lone, plain) refuses `Unread(LoneVertex)`. By reading, both refused before. The first answer is true. `meets()` in `holdings_rows.rs` asserts that the two orders agree.

**m3. An open point search is dropped even where the outlines then refuse.** BY-INSPECTION, likely.
- `within_both`'s `step` drops everything whenever no point is found, on the ground that "the outlines are read whole".
- Where the outlines end at a limit (`Refusal::Limit`, such as a lone vertex), they are not read whole. A box can then refuse with nothing open while a member has its point and answers.
- `climb_any` keeps such an open item, so its rule does not cover this. It matters to `Holdings` and `descent`, which report the refusal. `covers` takes a limit as covering, so it gives the same answer.

## NOTE

- **n1.** The torus bound is global (`min(r, R−r)`). A nearly horn-shaped fillet therefore has a tiny arm all round, even on its outer side where it bends at `r`. `within_the_bends` says "the tightest bend at `q`". By inspection, sure.
- **n2.** The brief says that `sided()` is `None` for parts of a face. It is `None` only for lines: a lost face region goes through the point search like any face.
- **n3.** `docs/predicate-dimension-audit.md` has no row for `ShellWitnessRead::BesideLine`, whose arm this PR changes. The gap is older than the PR.

## The claims

1. **No wrong body: holds in what I drew.**
   - 1,408 poses of thin copies: rod, cone, needle, frustum and tube of radius 1e-1 to 1e-4 and length 1 or 10, and a torus with the same tube radii. Tilted 0 to 1000 ε at the far end, about the foot or the middle, and slid 0, 0.5 or 20 ε.
   - No pose with a tilt of 3 ε or more answers. The poses that slid 20 ε and answered came out as two solids that differ.
   - 400 poses that are not copies (a conical pin in a round hole, a tilted rod in its hole, a rod against a frustum), ±0.5 to ±1000 ε. None answers at 3 ε or more. 37 of the 400 (148 lines) were not drawn.
2. **No right answer lost: false, by M1.** Otherwise it held. Bosses, pits, cones, rings, rounded and flared discs, small fillets, and slopes of 1e-1 to 1e-7 gave 8,616 result lines, each result met again with both operands in both orders. They are identical to the merge base's, and the volume identities hold. Of the pin lines, 8 changed, all from refused to built.
3. **The point is a sound proof: holds.** All three callers have the one-carrier verdict before they ask, and `one_sense` runs first. I read this and did not attack it with kilometre faces or slits.
4. **One answer on the record: holds in what I drew**, except m3 by reading. 896 boxes over 8 shapes, each against 5 members, from apart through a line to an area: no whole record differed with nothing open. With the author's third fault put in, differences show at once, so the probe can fail.
5. **The arm over a box: false**, M1(b).
6. **The faults.** The author's first turns three of the four sweep rows red, the least row at the ball. The second also turns three red, the least row at the rod. The third is seen by my box probe; I did not run its unit row. For mine, see m1.
7. **The rows' sentences: read, not measured again.** `work.py lint` passes with one warning, about another program.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **Q1/Q5, `join.rs` `within_the_bends` and `out_of_boundary`** (sure). Two readers in one function ask "which faces are at `q`" and answer it differently, one by boxes and one by placement. M1 lives in that gap. `beside_line`'s doc ("no farther out than the faces bend") hides it.
- **Q4/Q5, `curvature_arm.rs` `tighter_bend`** (likely). The new sentence says that a moved surface turns "by no more than that length over this arm". It is true only at a point of the surface. The function is now `pub`, and nothing says that the point must lie on both.
- **Q1, `within_the_bends` beside `within_carrier_bend`, `curvature_lever_arm` and the arms of `star::corner`** (likely). This is another spelling of "no farther than it bends". The PR files the corner's as a separate row, so the rule still has no one home.
- **Q7, `within_the_bends`** (likely). It folds `tighter_bend(own, s)` over the faces and also chains `own`, so `own` is counted twice. The chained term matters only where every near face is a spline or there is none.
- **Q1, `overlap.rs` `within_both`** (unsure). It is a small ladder written by hand with `any` and `is_ok_and`, beside `climb_any` in the same file. It swallows aborts, such as a face that does not walk or `OffCarrier`, together with misses.
- **Q2, `within_the_bends`** (likely). The doc is longer than the code and argues that a lost side is harmless, since the shell is asked by its faces' pairs. M1 shows that it then refuses.
- **Q2, `region_meeting`** (unsure). The `shares` closure is evaluated twice, once in `step` and once after it. A reader has to check that both see the same value.
- **Q3, `a_curved_body_moved_by_less_than_the_band…`** (likely). For the dome and the lantern moved along their axis, any `Escalated` passes, so those poses cannot go red if they get worse in band.
- **Q6** (sure). What the PR leaves (the corner, the spline sheet, the loft) is filed. The cone's axis and the global torus bound are not disclosed.

## What I ran, and what I only read

- **Ran**: a probe crate of my own against this head and the merge base (`ee765e7808`), at the default ε and optimised, and four of the author's nine rows of `curved_copy_against_itself.rs`, compiled into that crate, with and without six faults.
- **Read only**: the descent and holdings callers, the tracker rows and the log lines.
- **Left undone**: the elliptic-wall family on merged main; topo's unit rows (I stopped my build, which was queued behind another lane's); ε of 1e-6 and 1e-12; clippy and the gates.

**Kept in `/home/user/rv-11988`, not pushed**: probes at `eb96cb4d43d` and `92214493fe8` (`probe/rv-lab-11988`). The fault switches and prints are at `9ee4534fc34`, reverted by the next commit. `axis` shows M1(a) with no switch, and `axisbox 1e-5` shows M1(b). `RV_SEE=1` prints each reading, but only with `9ee4534fc34` applied. I removed my target directory and the merge-base worktree, so `main/Cargo.toml` needs a checkout of `ee765e7808` at `/home/user/rv-11988-base` to build.
