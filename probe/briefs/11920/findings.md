# Review of PR 11920 at b536f88ed01

## Verdict: APPROVE-WITH-FIXES, with one MAJOR by the brief's rule

**The MAJOR is demonstrated:** right bodies that main builds now refuse, but only as the *second* operation of a chain. It is a side effect of handing over the correct two solids. I would not hold the division back for it. The body has to say it, and it needs a tracker row. If you apply the brief's rule strictly, read this as NOT-MERGEABLE-AS-IS.

In every arrangement that I reached, the change itself puts each ring on the right piece.

**Still running or unread:**
- Boxes at ±1e-5 are half done: 64 of 120 cases, none wrong. Those at ±1e-8 have not started, and ±1e-4 was never queued. I will send the rest if you wake me.
- Main's boxes were compared in full at ±1e-6 only.

## MAJOR

**M1. A plate with a hole, less a V-ring that cuts a disc free, can no longer be cut again near the ring.** DEMONSTRATED, sure.

Plate `[0,4]²×[0,1]` with a square hole at (0.4, 0.4), 0.2 wide, less the V-ring of radius 1 about (2, 2). f64, default ε. Then:

| next operation | main | head |
|---|---|---|
| ∖ box `[0.8,3.2]²`, over the whole disc | **right**: 1 solid, V 10.2 | `SolidsOverlap { unread: CurvedPierceUnsupported }` |
| ∩ box `[1.6,2.4]²`, inside the disc | **right**: 1 solid, V 0.64 | the same refusal, either way round |
| ∖ the upper half | **right**: 2 solids | the same refusal |
| ∖ the lower half | builds, one solid short | the same refusal |
| a far corner or hole cut, a box united | builds, one solid short where the ring remains | builds, right count |

- It is the same with the hole inside the disc, or with both holes.
- **Main already refuses the same way where the plate has no hole**, since the ring alone gives two solids there. The gate cannot read two solids that touch along the cones' circle. So the fault is older, and this PR widens who meets it.
- In my drawn set, 128 turns with the right solid count on main refuse this way here, all of them follow-on cuts. In 342 more, main's count was wrong.
- The body's "main builds, refuses here" counts 36, "all one solid short". That is not true of chains. The nearest row I found is `work/bypiece/a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread.md`, which is about something else.

## MINOR

**m1. The half of the change for lines has no row.** DEMONSTRATED, sure.
- My mutant that skips `home_whole_rings` after a line leaves all seven rows green.
- The row's "groove beside it" case puts the groove on the side where the ring already lies on the right piece. The row's "*Breaks if*… a line that divides a face leaves a ring…" is therefore false.
- These documents do catch it: a through groove with a hole on its other side, or one on each side (main and the mutant refuse `RingOutsideOuter`, head builds). So does the ring with a groove at y = 0.5 in the plate above.

**m2. The PR cures a P1 row and does not say so.** DEMONSTRATED, sure.
- `work/parting/a-hole-beside-a-groove-refuses-where-the-block-is-trimmed-to-the-grooves-apex.md` is still open.
- Its block now builds two solids in every turn, from all seven first corners, with the hole on either side and on both. Main refuses with the hole at y = 3.
- That is its "Done when", and it would make the row that m1 lacks.

**m3. The refusals left in one operation are not all `RingInsideRing`.** DEMONSTRATED, sure of the words, unsure of the cause.
- 29 turns that main built one solid short now refuse `EdgeInFace { Unrecorded }`, for example a ring with a groove inside it and three holes (my seed 18).
- The new P0 row names only `RingInsideRing`. I did not check whether PR 11874 cures these too.

## NOTE

- **n1** (demonstrated). Curved faces with holes gain more than the body says. 82 turns of a holed ball less a rim's keel were `CurvedFace` on main and build here. So do 36 of a tube or cone with a hole, less a keel in its outer wall. None changed otherwise. No row covers this.
- **n2** (demonstrated). My box fixtures panic at ±1e-3 in three poses, on main and head alike. I did not trace whether the kernel or my fixture does it.

## The claims

1. **The loop that stays: holds.** By inspection, a line divides a face only along its outline. A line with both ends on one hole refuses `Pocket` before anything is homed. I ran a line across a hole's tongue, with a further hole on either side of it, and two such lines: `Pocket` on main and head alike. So keeping `face.outer` is right today, but it rests on those guards.
2. **A ring goes to its piece: holds.** My sampled even-odd test on plane faces found no ring outside its outline or inside another, and no two faces overlapping. Curved faces were judged by tier 3, volume and solid count only. Rings that touch the circle refuse as filed.
3. **No right body lost: FALSIFIED by M1** for chains. For single operations I found none lost, in either order of the operands.
4. **Each body is right: holds.** On about 200 drawn plates less rings and grooves, the solids agree with a flood fill of the drawing. The exceptions are four plates with a groove within 0.08 of the edge, where my one section misses a thin strip. No volume failed to add up. A second operation is M1.
5. **`divide_closed`'s loops: holds** for circles on planes, spheres, cylinders and cones, and for rings about one centre. **Ellipses were not reached**: my tool with an elliptical tip refuses `Pocket` even without a hole.
6. **Over a box: holds so far.** Ten poses, three bases, six members each:

| half-width | cases | certify | wrong |
|---|---|---|---|
| 1e-9 | 120 | 54 | 0 |
| 1e-6 | 120 | 42 | 0 |
| 1e-3 | 120 | 30 | 0 |

   At ±1e-6 nothing that main closed stays open here, since main closed none of the 120.
7. **The rows can fail**: five of my six mutants turn rows red (no homing after a circle, the wrong `remainder`, the two loops swapped, every ring moved, the old guard back). The sixth is m1.
8. **On today's main** (6b93703ae9): it merges clean. The seven rows pass at 1e-9, 1e-6 and 1.37e-12, each alone in 0.10 to 1.00 s. I built the libraries and this one test file there, not topo's or sweep's own test binaries.

## Style

Exercised: Q1, Q3, Q4, Q5, Q8. **S1 and S2 matter most.**

- **S1** (Q3, sure). `a_closed_rim_parted_second_divides_its_face` lists only the turns that main does not refuse, by number. A reader cannot tell a turn left out for PR 11874 from one that fails for a new reason, and the "beside" case hides m1.
- **S2** (Q5, sure). `slit.rs`'s header says "So the body does not depend on which edge is parted first". The PR files a P0 where some turns build and others refuse. CLAUDE.md asks for a *Not yet* with a link beside such a rule.
- **S3** (Q1, likely). `home_whole_rings` is a thin door on `rehome`, so there is no second reader, which is good. But the two callers name `remainder` differently: the fate cut passes the loop its chord left, and this one passes `outer` for a line.
- **S4** (Q2, likely). That `outer` is the right loop for a line depends on the `Pocket` guards in `close_strut` and `part`, and nothing at the call says so. Whoever lifts `Pocket`, as its row asks, will break it.
- **S5** (Q4, likely). `rehome`'s doc still argues its premise from "the kept copy's edges" alone. The parting's lines and circles are a second reason that no ring is crossed, and are not mentioned.
- **S6** (Q8, unsure). `part` now carries `divided`, `remainder`, `copies` and `fused` as separate locals through three ways of dividing. `Disc` names three of these for one way only.

## Ran, and only read

- **Ran**: my crate `/home/user/rv-lab2` (`plane`, `curved`, `beside`, `chain2`, `trim`, `mybox`, the seven rows) on main 82484eb79a, on head, and on head merged with main. The mutants are an uncommitted diff in `/home/user/rv-11920-merged`.
- **Not reached**: the torus and spline walls, and part of the ball and tube set, which timed out.
- **Only read**: `rehome`, `disc_loop`, DESIGN's clauses and the tracker rows. I ran no suites, clippy or gates.

## State

- Nothing pushed, posted or committed. The worktrees `rv-11920`, `rv-11920-main` and `rv-11920-merged` and `/home/user/rv-11920-target` remain.
- A failed `cd` of mine briefly put `head/`, `main/`, `merged/` and `env.sh` in the shared checkout `/home/user/cad`. I moved them to `/home/user/rv-lab2/stray`, and the checkout is clean.
- A safety check refused a clean-up command of mine that would also have removed `/home/user/rv-11874-target`. It is left over from the last review, and someone can delete it to free disk.
- One command was blocked because it held a `cargo check` outside the build lock. It never ran.

---

# Decisions of the orchestrator (2026-12-27)

**M1: the division lands, option (1).** What main hands over after the first cut is a wrong body: one solid where there are two, with nothing said. That some of its later cuts come out right does not make it a body to keep, and main refuses the same second cut wherever the plate has no hole. A loud refusal is the better state. The conditions: the body says it with the reviewer's table and the figure (128 turns of the drawn chains), "all one solid short" is held to single operations, and a **P1 row in work/boxfinish** carries the document (plate, V-ring, box), says that the plate without a hole refuses on main too, and names the reader that refuses. A trace of at most 30 minutes for the row: which edge and which face give `CurvedPierceUnsupported`, and which of the open units would read that touch, if any.

**m1: TAKEN.** The row for the line half is the trimmed block with a hole beside its groove, on either side and on both; the mutant without `home_whole_rings` after a line must be seen red on it. The false "*Breaks if*" goes or becomes true.

**m2: TAKEN.** The P1 row `a-hole-beside-a-groove-refuses-where-the-block-is-trimmed-to-the-grooves-apex` closes with this PR on that row, with volumes and solid counts in every turn.

**m3: TAKEN.** The 29 `EdgeInFace { Unrecorded }` turns are run on 11874's head. Cured there: one sentence in the P0 row. Any that stay: a row with the document.

**n1: TAKEN** as one row: a holed ball less a rim's keel, solids and volume. **n2**: whose panic it is, in one line; a kernel's is a P1 row.

**Claim 5's gap**: a tool with an elliptical tip refuses `Pocket` without any hole. One line: does main refuse it too, and which row holds it.

**S1 TAKEN**: the row tells the turns left out for 11874 by their refusal (it asserts the refusal's name) and not by number. **S2 TAKEN**: *Not yet* with the link in the header. **S3, S4 TAKEN**: one name for the argument, and a sentence at the call on why the outline is the loop that stays, naming the `Pocket` guards; the `Pocket` row says that whoever lifts it must look here. **S5 TAKEN.** **S6 ARGUED DOWN**: no change here.

**The boxes at ±1e-5 and ±1e-8**: enough as they are (360 cases at three widths and 64 at a fourth, 0 wrong). Not continued.

No second review. The fixes are read by the orchestrator.
