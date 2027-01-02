# Review H: PR 12521 (`lathe/mend-spline-wall-reds`) at c5b67cfead, against e1dce9dca5

**Verdict: APPROVE.** No wrong body, no real step flattened, no dependence on order. One note is worth a sentence in the code; nothing blocks.
Bodies "without" below are the same binary with the new function returning at once.

## Findings

1. **NOTE, seen. What bounds the move is the certificate, and much tighter than a band of height.** A restated row keeps the edge's 3D curve, and a point of it slides
   along the helix, `2πR/P` times the height (19 for M6). So a height off by 0.5 eps is judged as 8.5 eps. A tube (2.70 to 2.85 mm) on the cut end builds with the plane
   0.01 eps off and refuses at 0.1 and 0.5 eps with `EdgeUndescribed { failure: Chart, cause: DescriptionUncertified { check: StatedImage } }`, which is counted as the kernel's failure
   ("every other failure is the kernel's", `of_describe`). Without the function the same poses refuse too (`ResultInvalid`, `CurvedSideUnread`), so no body is lost; the words changed.
   This is also the answer to question 1: no restatement can flatten a height of more than about eps/10 on an M6 thread. The doc of `state_one_row_a_side` could say that the
   certificate is the guard, as "two rows of a wall that come to one vertex are one row" alone does not say within what.
2. **NOTE, read. A loop of a wall that is all rows is passed over** (`describe.rs`, the `position(..)` `else { continue }`). The comment explains why the walk starts at an edge that is no row, and
   not that such a side would keep two values. I found no body that has one: coils of round wire have struts. A clause would do.

## The questions

1. **One row in truth: holds.** A counterbore `d` lower than the cut end, and a thread cut twice `d` apart, then thin and wide shanks, `d` from 0.3 eps to 1e-5 m (three poses each):
   from 20 eps up every step stays and the volume is right to the pad; from 1 to 10 eps each refuses by name, and 1e-8 and 1.1e-8 mostly do. Under eps the two planes are one plane to the Boolean with the
   function or without it: at `d` = 0.9 eps the counterbore takes nothing, 0.28 eps times the area off, the same without. A shank 0.3 to 3 eps off the cut refuses earlier, in `Coincidence` or `ScrewStand`
   (at 0.95 eps as `JoinDesync`, "a site lies on no component of its section", without the function too). In the random bodies the largest move was 1.5e-14 of the chart.
2. **Which value wins: holds at this head.** Instrumented: in all my runs no run of a loop held two old values (claim 4), none was all new with several values, and no old edge named another slot.
   Row values are bit for bit the same in both orders of the operands: 40 of 40 at 1e-9 and at 1.37e-12, 22 of 22 that build at 1e-6.
   Chains of three and more: bar and tube, each first, both as one operand of two solids, and a tool whose end is two planes from two bodies: 48 of 48. Coils (two walls), bars over a part of the end: 96 of 96.
3. **Other holders: in step.** Every result passes `validate_geometric`, meshes, and writes STEP: 40 of 40 at 1e-9 and 1.37e-12. Later cuts read it: see 5. I did not read the STEP back.
4. **Other walls: no such fault found.** Cut lofts (four sides twisted; arcs; four sections, cubic) and a cut cone, with a thin bar, a bar over the rim and a wide one on the cut end, either order, eight poses at 1e-9:
   180 of 192 build and are right. The 12 that refuse are a bar over the rim of the twisted loft, by `PierceCurvature` or `CurvedSectorSideUnsupported`, before any volume. Not tried: a path sweep, a revolved spline.
5. **Bodies: hold.** 40 random threads at each eps: both hands, slides, whole and part turns, cut at both ends, turned in space, to 0.5 m off the origin, a shank on each end, either order; then cut at mid thread, cut flush at the
   shank's own plane, and bored.

   | eps | with | without |
   |---|---|---|
   | 1e-9 | all 280 volumes right, worst 0.001 eps times area | 2 of 40 shanks refuse, either order, and 2 of 38 second ones |
   | 1.37e-12 | all 280 right | the same counts |
   | 1e-6 | what builds is right | the same refusals, one for one: `PierceCurvature`, and faces whose area is in the band |

   To 50 m off at 1e-9: 24 of 24 with it, 3 refusals without. Also right, 12 of 12 each: a shank built from another origin, then a flush nut, then the shank cut off, then a new shank.
   `topo::split` refuses every thread here (`CurvedBooleanUnsupported`, `Approx`), which is not this PR's.

Your last question (11119de2ea3) was dropped as you said.

## Style

- `describe.rs`, the restating loop: the nested `if let .. && let Pcurve::IsoLine` changes nothing in silence if the statement is no row, and then restates it as it was. `row_stated` has just said that it is one, so an
  `unreachable!` or one helper that both reads and sets the value would hold that. Likely. Q5, Q1.
- `ops.rs`: the two calls now take different lists (`worklist`, then `seam_edges`) under one comment that explains the first. The reason, that the old edges say the value, is only in the callee. Likely. Q8.
- Q2, Q4, Q6, Q7: nothing. The value could instead come from the shared plane where the row is stated (`Standing::plane`), but the planes are two bodies' there, so I would have done it here too.
- Q3: the row can fail. Without the function it is red at 1e-9 (left, one turn) and 1.37e-12 (right, 0.9), and green at 1e-6, as the PR says.

## What ran

The head at opt level 1, one build at a time; the PR's row at the three eps, with and without the function; `scripts/work.py lint` clean. The step, chain, coil and loft probes ran at 1e-9 alone.
The lofts and the first offset table ran on 93f0180e6b, whose function differs only in which edges are new.
**Not checked:** `Interval`, clippy, the fast suites, the slow set. Runs 5 m and 50 m off at 1.37e-12 hit their time limit: as far as they got, no refusal with the function, several without.
Probes: `probes-d/h/` (`review_h.rs`, `h_edits.diff` with the instrument, logs).
