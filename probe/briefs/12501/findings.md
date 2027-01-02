# PR 12501: what becomes of each finding

Reviewed at e9b2432ff94 (one FULL review), NOT-MERGEABLE-AS-IS, one MAJOR. The report is below, whole, and the lane's own reading of it is taken where the table does not say otherwise.

| Finding | Decision |
|---|---|
| **M1**, two rims a few ε apart ALONG the line read parted, and the pair then refuses | **Fix**: the strip is applied along the line too. The row (30, 1e3 and 1e5 ε short of the notch's end) at three ε, and the reviewer's table of gaps as it stands now: 11 ε to 7e-6 builds. Their 480 scenes at 1e-9 and 1e-6 once more on the fixed head: 0 operations that main builds refuse. |
| **m1**, a segment of no length loses its derivative at a dual | **Fix**, as written, with the row in geom. |
| **m2**, two texts made false and no open row | **Fix**, as written. The P2 row holds while only seed 137 at 1e-6 is known. Say in it that main refuses that seed too. |
| **m3**, the surviving mutant has a scene | **Fix**: the half disc as a row, and the body's sentence goes. |
| **m4**, six guards that nothing reds | Three rows as written; the lone-vertex cover goes, with the sentence why in the PR's body. `sure` and a circle's whole-turn extent: the same rule for both, a row that reds or the guard goes. If neither can be had, say in the body why each stays. |
| **n1**, `is_off` is asked off the record | Your argument (the carriers' touch is decided on the record before this door, so every member is in the band of both) goes into the function's doc in one sentence, and ONE box row holds it: a box at whose middle the residual straddles, record and answer against its members'. |
| **n2**, the circle arm is almost unreached | A line in the body. |
| **n3**, nothing says why the two readings stand in this order | **Fix**: one sentence at the code, the true reason (the record, not the price). |
| **n4**, **n5** | **Fix** in the title and body: nine of 200 at 1e-9, one left at 1e-6; what thick less thin does. |
| Style Q1, the cutting written twice | **Fix**, as written: one helper. |
| Style Q1, the strip's radius from the jet and from `Tangency::parting` | **Fix**, if the two are one number on every pair that reaches the door: take the one that the guard uses. If they are not, say in the doc on which pair they part. |
| Style Q2, "must stand apart" does not say by how much, nor that it means along the curve as well | **Fix**: it is the sentence where M1 hid. |
| Style Q3, the floor fell from 60 to 55 | **Fix**: name the boxes that must be answered, as fixtures, and let the sweep claim only equality with the members. |
| Style Q4, Q5, Q6 | **Fix.** |
| Style Q7 | Leave. |

The fourth red of the hosted run (`a_finishs_session_box_falls_back_where_the_covers_decide_nothing`) gets its new body in the same push, and the PR's body names the other callers of `geom::Cover`.

**The delta review** covers M1's fix in both directions (apart by 11 ε builds; what only just touches is not read apart), the helper, the cover that went, and n1's sentence.

---

# Review of PR 12501 at e9b2432ff94c2689abc409e89320179b42a06125

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, and it looks small to cure. I found no wrong body, no wrong volume, and no pair read apart that meets. The fault found runs the other way: poses that main builds right now refuse.

## MAJOR

**M1. The strip is applied across the line and not along it, so poses that main builds now refuse `CurvedPierceUnsupported`.** DEMONSTRATED, sure.

- **The code.** `by_the_pieces` (`crates/topo/src/census/one_carrier.rs`) takes each face's pieces with its near edges' extents, and calls the pair apart once these part *along* the curve by more than the band. So two rims 20 ε apart along the line, both on it, read `Parted`. The pair is unglued, and the crossing layer then meets a near-touch that it cannot read. That is the failure the strip was added to prevent, in the other direction.
- **The scene.** ε is 1e-9. A rod has r 0.75, z 0..1, and a slab cut out of it at z 0.25..0.75 past x = 0.65. A rod of r 0.25, touching it at x = 0.75, stands in the notch from z = 0.25 + gap to 0.73.

| gap | main | this head |
|---|---|---|
| 0 and 0.5 ε | builds | builds |
| 5 ε | escalates | escalates |
| 11 ε to 7e-6 | union and subtract build, union at its closed-form volume | `CurvedPierceUnsupported`, both |
| 1e-5 and wider | builds | builds |

- It is the same at all three seam turns tried.
- **In my drawn family** (480 scenes, six operations each):

| ε | main builds, head refuses | main refuses, head builds |
|---|---|---|
| 1e-9 | 48 operations, 8 scenes | 24 operations, 4 scenes |
| 1e-6 | 24 operations, 4 scenes | 6 operations, 1 scene |

- **The cause is isolated by two switches on this head.**
  - With the pair forced glued, every gap in the table builds again.
  - With one side's extents widened by the strip along the line, every gap builds again. At 1e-9 all 8 scenes recover, the 4 gained scenes stay, all 200 flush rods keep their answers, and all 16 unit rows in `one_carrier` and `line_runs` pass.
- **Why the lane did not see it.** Going by the body, its 3,888 operations draw the distance of an edge *across* the line, and no gap along it. Its "every line the same" is true of that set only.
- No row covers this.

## MINOR

**m1. `segment_nearest` loses its derivative at a dual over `f64` on a segment of no length.** DEMONSTRATED, sure; the consequence is unsure.
- The foot is 0/0 there, so the new arm is taken, and `d.norm()` has no derivative at zero. `between` then hands on a NaN tangent.
- In 200,000 draws heavy in such segments, 100,257 gave a NaN tangent here, and none did on main. Values are unchanged.
- It happens for a segment along the line from a line site, and for a point segment from a point site.
- I did not find a shipped reader that uses this tangent. Claim 6 as briefed is false at a dual. The PR's own row tests member, `Interval` and `Sym` only.

**m2. Two standing texts are made false, and the remaining gap has no open tracker row.** BY-INSPECTION, sure.
- `crates/topo/README.md:362-364` (C4) says "*Not yet*: a pair that no reading answers is glued", and links the issue that this PR closes. The gap remains: flush rods, seed 137 at ε 1e-6, still refuse `CurvedPierceUnsupported`, because a seam is inside the strip and the pair is unread.
- `docs/predicate-dimension-audit.md:984` still says that `stand_along` is answered "by the first of a point of the curve placed in both faces and a direction". `OneCarrierRead::PiecesGap`, a new margin, has no row there.

**m3. The surviving mutant has a scene.** DEMONSTRATED, sure.
- The mutant is "a run beside an unread corner taken as known". Use a smooth edge, not a corner: a flat's arc edge of radius 1 whose nearest point is 3 to 8 ε from the line, and whose two ends are at unequal distances along it.
- The window is the whole arc's range, so its middle is well clear and places decidedly.
- As built, `pieces_in_face` gives `([(0.425, 0.425)], whole: false)`. The mutant gives `([(-0.05, 0.9)], whole: true)`.
- So the guard does work, and the body's "its middle is unread too" holds of corners only. The scene is in `corner.rs`. It needs a bulged profile.

**m4. Other guards that no unit row reds.** DEMONSTRATED at ε 1e-9 and 1e-6, sure. Each of these, switched off or altered, leaves all 16 rows green:
- `!(ours.whole && theirs.whole)` in `by_the_pieces`
- `is_off` in `pieces_in_face`
- `sure` taken as always true
- the lone-vertex cover
- the circle's turn copies in `apart_along`
- a circle's whole-turn extent

## NOTE

- **n1. `is_off` is asked off the record.** BY-INSPECTION, unsure. A box whose residual straddles goes on to place the point, where a member definitely off says nothing. So a box could certify `Meet` over a member that is `Unread`. Main's `placement_unheld` measured the carrier itself. I built no scene.
- **n2. The circle arm is almost unreached.** DEMONSTRATED for what I drew, likely in general. None of my ball-in-a-bore scenes that were logged reached `stand_along` with a circle. In 1,500 of the earlier hunt's lattice draws two pairs did, against 369 on a line. `circle_unglued` drops a circle with a foreign edge within ρ first.
- **n3. The order of the two readings is not quite a price alone.** DEMONSTRATED.
  - Swapped, all my operations answer the same (480 scenes at 1e-9, 200 at 1e-6).
  - The box-and-members row goes red at 1e-9, because a member leaves an escalation beside its answer.
  - The head's doc no longer makes the "price" claim, so the brief is out of date there. Nothing says why the order is what it is.
- **n4.** One flush-rod seed of 200 still refuses at ε 1e-6 (main: 10). The title's "nine of 200" is right at 1e-9 and does not say so.
- **n5.** On those rods, thick less thin refuses on 194 of 200 on both (`ResultInvalid`, `EdgeInFace`). The body counts only union and intersection.

## The claims

1. **Holds by argument.** At a fixed station, a point in the strip reaches the curve, or an edge at that station, without leaving the strip. What fails is the step after it: stretches that stand apart only just (M1).
2. **Holds, by inspection.** The pairs that reach the door are plane and wall, two parallel walls, and coaxial surfaces of revolution. Relative curvature is constant along each. A cone's ruling and a spline are refused before it.
3. **Holds, by inspection.** For a plane and a cylinder, and for nested cylinders, `s²/2ρ` with `s` the chord is exact or within a small factor that the strip's own factor of 4 covers. Where elliptic walls also cross, the pair is `Unread` earlier.
4. **No fault found.** The looseness is a few ε, as it was before.
5. **No closed record that no member has was found.** I ran the author's row, and it passes at both ε. I wrote no box generator of my own. See n1.
6. **`f64` is bit-identical over the 200,000 draws.** `Interval` has no miss, and the total width is smaller (47,579 against 63,228). A dual moves (m1). Its two callers are `Piece::Segment`'s nearest and `tube_nearest`.
7. **200 flush rods at 1e-9:** main 191 and 9, head 200 and 0. At 1e-6: main 190 and 10, head 199 and 1. My own family had no wrong volume, no panic, and no second operation whose two parts fail to add up, on either side.
8. **The author's three mutants each red a row.** See m3 and m4 for the rest.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **Q1, sure.** `pieces_in_face` and `line_runs_through_faces` (`crates/topo/src/line_runs.rs`) cut, clamp, sort, skip short runs and place middles by the same steps, written twice. They already differ: one treats an off-carrier station as a fault, the other as silence. The filed leafrecord row speaks of reading three times, and not of two copies of the rule.
- **Q6, sure.** The *Not yet* in `stand_along`'s doc (an edge counts all along itself, a circle all round) has no tracker link, and the issue that holds its text is closed. The README's *Not yet* is m2.
- **Q1, likely.** `strip_beside` derives the parting radius from a jet. For a circle, `Tangency::parting` already carries it, and the door's guard uses that one. Two sources for one quantity.
- **Q5, sure.** `line_runs.rs`'s module doc still says "One reading ([`line_runs_through_faces`]) cuts the line". There are two now, and `pieces_in_face` is not mentioned.
- **Q2, likely.** "Within the strip they are not told apart" is argued across the curve only. The doc's "those must stand apart" does not say by how much. That sentence is where M1 hides.
- **Q3, likely.** The floor in the box row fell from 60 to 55 with 56 answered at one ε. It is a floor on a sweep, the mixed shape that the implementer discipline warns of.
- **Q4, likely.** `work/tang/a-rim-split-on-a-glued-line-…md` also sends its reader to the closed issue for what is left.
- **Q7, unsure.** `held` keeps single points and runs in one list, so a cut point appears beside the run that it ends. It is harmless, and reads oddly.

## What I ran, and what I only read

- **Ran:**
  - the 200 rods, main and head, at both ε
  - my family of 480 scenes: bore with keyway, slotted plug, rods with one or both notched, a notched rod and a flat, a ball in a grooved bore. Six operations each with a second operation, main and head, at both ε
  - the gap scan at 1e-9
  - the segment comparison
  - the 16 unit rows under 15 switches at both ε
- **Cut short:** the run with unread pairs read as apart finished at 1e-9 only, with no wrong volume. The ball family's switch runs were stopped after two switches. My gap scan gave nothing at 1e-6, since its widest gap makes a rod of negative height; the 1e-6 evidence for M1 is the drawn family's.
- **Only read:** leaned posts, whole operations over boxes, and the body's 3,888, 1,232 and 6,000 counts.
- **Not run:** ε 1.37e-12, clippy, the gates, any whole suite.

Nothing was pushed and nothing was posted on GitHub. The probes and mutant switches are commit fd82046975d, detached, in /home/user/rv-12501 under probe/review-12501/ (scan.rs is M1, corner.rs is m3, seg.rs is m1, fam.rs is the family). That commit also patches topo's source with the switches, so do not merge it.

(End of the report. The reviewer has finished; I keep the agent and its worktree for the delta.)
