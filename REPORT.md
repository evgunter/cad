# Review r1 of PR 10930, an opened shell can end its walls square

Frozen head `7fc23eb07f2`, against main at `6d13b58b2e2`. Line numbers are the
frozen head's. Nothing from another review was opened or glimpsed.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no body that is wrong by O4's
text in 930 random openings or 16 hand-made families (n1 has one residue), and
flat is unchanged.
What needs mending is the refusals. Ordinary parts that open flat, and one kind
that flat sends to square, refuse square with a reason that is not so, or one
that neither O4 nor the PR lists. Square is the GUI's starting mode, so users
meet them.

## Method
`crates/sweep/examples/review_square_probe.rs` on this branch.
- **Oracle.** For a convex solid the hollow is the body less each kept wall's
  slab, each slab stopped at its own ends. It is clipped from half-spaces,
  with no kernel code. Curved cases use closed forms.
- **Openings.** `frustum` (mouths with uneven leans, some nearly level),
  `general` (random polyhedra, one or two mouths), `many` (16 to 32 sides),
  `sets` (any set of faces, adjacent ones too).
- **Mutants**: `MUT=<name>` in `square.rs`, `shell.rs` and `square_end.rs`.

## Findings
### MINOR
**m1. A mouth on one tapered face refuses, for a reason that is false.**
`square::whole_mouths` and `side`, `crates/topo/src/shell/square.rs:850,887`.
A bore with a taper of 0.25 or -0.25, opened at its one conical face, t 0.2:
flat opens. Square says "the open face shares an edge with another open face.
There is no way through yet". One face is designated, and its only such edge is
its own seam. A countersunk hole opened at its cone (4 by 4 by 1 slab) refuses
the same way at every gap tried, 0.13 to 0.3. The straight bore opens both ways.
The PR lists only "two opened faces that meet at an edge, as flat does". Flat
does not refuse here, and no row holds it. DEMONSTRATED (cases N, B). Sure.
**m2. `NoFlatEnd` offers square where square refuses.** `shell::ends_square`,
`crates/topo/src/shell.rs:5508`. It reads the lean at three points and the
offset of the opened face. It reads neither the edge's kind nor the rest of the
body, so it is a second answer to what `square::read` decides.
- Round bar (r 1) under a lid tilted along its crease by 0.01 or 0.05, t 0.2:
  flat says "A square end would have one. Recourse: open it square". Square says
  "narrows along an edge that is neither straight nor round. There is no way
  through yet". Tilt 0 opens.
- m3 and m4 are two more kinds where the offer is false.

The PR says that it "offers a square end only where there is one". That holds
for its sample only. DEMONSTRATED (cases F, D, E). Sure.
**m3. `OpeningShallow` refuses a body that is not shallow where its ends are.**
`square::clear`, `square.rs:202`, called at `shell.rs:2553`. A slab with
rounded top edges and a box pocket from below, in the middle, 0.25 or 0.35 m
under the top, t 0.2. The ends stand only round the perimeter, clear of the
pocket. Flat offers square, and square says "0.25 m deep there, and the walls
need more than 0.4 m". The same slab unrounded opens in both modes, and so does
the rounded one over a ball void at the same gap. The second way moves the whole
opened face in to the deepest foot and gates it as a wall. O4 and the row
describe only an end that reaches the wall across from it. DEMONSTRATED (D). Sure.
**m4. The second way refuses a hole that stands clear of the end.** A box with
round uprights opened at a side, with a hole through the floor 0.25, 0.3 or 0.39
from that side, t 0.2. The definition's body exists. Flat offers square, and
square refuses `Face`, "carries an edge of a face into another edge of that
face". Gap 0.45 opens. The cause is m3's: the depth of the move, which the
module says "shows in no" answer (`square.rs:17`), decides whether the opening
builds. No row, and not in O4. DEMONSTRATED (E). Sure.
**m5. A hole just under a narrowing mouth refuses `NotValid`.** A wall that
leans in at 0.5, a hole of radius 0.3 through it at 0.12, 0.15 or 0.19 under the
mouth, t 0.2. Flat opens. Square says "the assembled thin solid is not a
finished body ... a hole in a face touches the face's outline", with "move the
hole so it lies strictly inside the outline", which it does in the author's
body. The cut moves the mouth edge down the wall's inner side past the hole and
does not read the edges it moved against the others: `edges_apart` runs in the
offset doors only, before the cut. Tier 3 catches it, so nothing wrong is
served, but the answer reads as a defect of the kernel. No row, and not in O4.
DEMONSTRATED (A). Sure.
**m6. A short side between two ends refuses `Short`, which nothing lists.** A
mouth with a side of 0.5 or 0.3, t 0.2, opens flat and refuses square (0.9
opens). It took 8 of 450 `general` openings, 4 of 300 `frustum` and 33 of 180
`many`. It is the commonest refusal that flat has not. O4's
*Not yet*, the PR's "What square refuses" and the tracker all omit it, and no
kernel row holds it. A thinner wall opens it, but the text says "There is no way
through yet". DEMONSTRATED (O and the random runs). Sure.
**m7. Two ends that meet refuse `OffsetsCross`, in untrue words, with keys that
name nothing.** `moved_walls_cross`, called after the cut (`shell.rs:2584`). 4
of 450 `general` openings open flat and refuse square with "their inward offsets
cross and the cavity would self-intersect". The offsets are the ones flat has
just used: it is the ends that meet. `face` and `other` are then faces of the
hollow. In 2 of those 4 both were absent from the operand, and in one more one
was. The error's own doc promises "one of the two planar faces". Not listed, no
row. DEMONSTRATED (`fuzz 1 150 general`, cases 91/1, 91/2, 95/2). Sure. `site()`
does not give these keys, so no user text names a dead face.
**m8. `NoSquareEnd`'s advice sends the author nowhere.** `shell.rs:1057` and the
text after it. Every reason ends "There is no way through yet". For the elliptic
edge, the slid seam, `Short` and m1's bodies, opening flat works. For `Round` and
`Short` a thinner wall works. It names no wall, though the PR says that it "names
the wall": the key is in the variant, and `ShellError::site` (`shell.rs:880`)
returns nothing for it or for `OpeningShallow`. DEMONSTRATED. Sure.
**m9. The elliptic refusal reaches further than is told.** An ordinary box with
rounded uprights and a 5% draft, opened at its narrow end, refuses square and
opens flat. The PR and the row speak of "a tube cut on a slant". A draft on a
rounded box is the commoner part, and the row's extent sets its rank.
DEMONSTRATED (I). Sure.
**m10. Four readings can be broken with every row green.** All 16 rows of
`shell_square_ends.rs` pass at 1e-9, 1e-6 and 1.37e-12 with:
- `starts`: `lowest_foot` (`square.rs:323`) ignores where the opened face falls
  away first. Case P (a wall that meets a falling round first, n.m 0.02 and 0.05)
  opens right now and refuses `NotValid` under it, so the reading matters.
- `foot`: the other half of that minimum. Case P does not see it either.
- `one_surface` (`square.rs:1549`) always false. I found no body that needs it.

And `ruling`, the PR's own "least sure", is red at 1e-6 only: at the default ε
its row cannot fail. `SquareEndBar::Corner`, `Curved`, `Short`, `BesideOpen` and
`Round` have no kernel row that names the reason. DEMONSTRATED for the mutants,
BY-INSPECTION for the reasons. Sure.
**m11. A nearly level end gets the wrong way out when the pair reading is the
undecided one.** At 1e-6, 16 of 300 `frustum` openings refuse square with
`Escalated`, "change the wall thickness, or move the geometry, or ... tighten the
tolerance". Flat opens every one, and `SquareEndUndecided` would have said so. The
PR reports this class (its "seven"), not the advice. At 1.37e-12 rounding does
the same: 29 of 300, and 3 of 450 `general`, with margins of 1.4e-12 to 1.3e-11
on openings that are decided at 3e-12 and at 1e-9 where I tried them.
DEMONSTRATED. Sure.
**m12. The head is not formatted.** `demos/tour/tests/klein.rs:128,161,191`: the
pre-push hook refused my push for it. The PR says that fmt ran on both heads. My
branch formats the file, to be able to push. DEMONSTRATED (`rustfmt --check`). Sure.
### NOTE
**n1. O4 does not say where a wall that is not beside the mouth stops.** In 28 of
450 `general`, 5 of 300 `frustum` and 43 of 180 `many` openings the kernel's body
holds less than "every kept slab, run on", by 1e-7 to 2.9e-3 of the body. The
missing piece lies past the end of the wall next to it. I sampled six such
bodies: of 548 missing points none is straight in from a kept face, so no wall
there is thinner than `t`. A rule that stops such a wall with its neighbour
matches 75 of the 76 to 1e-7. The last (`many` 2/20/0, two mouths) stands between
the two rules, 2.7e-6 from the second, and I did not find why. The bodies look
defensible, and the page should say which rule it is. DEMONSTRATED. Sure of the
numbers, likely of the reading.
**n2. One corner name passes from one wall's foot to the other's.** The vertex
`EndCorner(v)` is where the lower end leaves the higher. Where an edit makes the
other wall the lower one (leans 5 and 12 degrees, then 14 and 12) the name
resolves in silence at the other end's foot, while `EndSide` goes loudly. The row
says "no name passes to another thing". It fits the role as defined
(`role.rs:1885`), so either the claim or the name is off. DEMONSTRATED
(`crates/editor-core/tests/review_names.rs`). Likely.
**n3. The PR's 1e-6 and 1.37e-12 rows** still read "running". BY-INSPECTION. Sure.

## Claims
1. **Ends are O4's, nothing leaves the body, no wall thin: held**, on every body
   that opened, against the oracle and closed forms. n1 is a gap in the text.
2. **No wrong body: held** as far as tried: two mouths on a narrow wall, narrow
   mouths, holes, voids and pockets under a mouth, inner loops, a cavity's wall,
   small leans, long thin walls, 16 to 32 sides. Two solids and a boss: not tried.
3. **Flat and closed as they were: held** for bodies, names and refusals. Body and
   naming digests of 1,070 flat openings are equal on main and here, and
   my hand-made flat and closed shells (84 each) differ only in the new "open it
   square". Cost: not settled.
4. **Refusals: fell** (m1 to m8, m11). No panic of the kernel in any run: 320 sets
   of faces, 242 of them with faces that share an edge.
5. **Corners: held.** A cone meeting a plane at ten slopes and two thicknesses,
   nearly level ones too, matches its closed form.
6. **Two ways, one body: held.** Forcing the second way over 750 openings gives the
   same volumes wherever both build. Forced, it refuses 3 that the first way opens
   and the slid-seam row changes, but the shipped choice takes the first way there.
   The choice never cost a body that the first way builds. m3 and m4 are
   bodies that only the second way could make and does not.
7. **Names: held in the main.** Nothing moved to flat or back goes wrong, and the
   new roles are appended. See n2. Arena order: only the PR's own row.
8. **What follows: held.** 142 opened polyhedra cut in two add up, and their unions
   too. 141 refuse a second shell with four planes at a corner, as the PR tells.
   STEP: the PR's row reads well, and I did not run it.
9. **Rows can go red: held for the four asked** (direction, height, corner step,
   undecided), and for the choice of way. **Fell** for m10's four.
10. **ε: held.** The 16 rows pass at all three. The hand-made cases give the
    same answers but for two at 1e-6, both undecided and typed. See m11.
11. **Callers: held by inspection** (mode required in kernel and Python, GUI starts
    at square, old documents open). No caller was run.
12. **Text: fell.** O4's *Not yet* omits m1, m4, m5, m6 and m7, and its shallow
    entry is not what the code refuses (m3). "Moot" is fair for the findings on
    ends that left the body. Two in the table are not closed: false reasons are
    back in m1 and m3, and the walkers are only partly carried over (s2).

## Deviations
- Reported: elliptic edge, slid seam, second shell, undecided ends, mitre unbuilt,
  walkers carried over in part.
- Silent: `Short`; m1; m4; m5; m7; the extent of the shallow gate and of the
  elliptic edge; m12; "names the wall"; "offers a square end only where there is one".

## Rubric
- **Idiom and structure: 4.** One cut routine after one hollow, typed reasons, a
  clear split of reading from building; held back by two answers on "is there a
  square end" (m2).
- **Test quality: 4.** Closed forms, 10 of 14 mutants red; refusals thinly held.
- **Doc and comment honesty: 3.** The definition and the rows are exact, while the
  list of refusals and the "only where" claim are not.

## Style
Exercised: Q1, Q2 (nothing found), Q3, Q4, Q5, Q6, Q7. Q8: I had
the context, except that of the names README I read only the shell's parts. **s1 and s3 matter most.**

- **s1 (Q1), sure.** `shell.rs:5508` `ends_square` beside `square.rs:252` `read`.
  Two functions decide whether an edge has a square end, by different readings.
  They disagree on real bodies (m2), and nothing ties one to the other. The class
  is an offer computed apart from the thing offered.
- **s2 (Q1, Q7), sure.** `square.rs:161-191` has `start`, `edge_of`, `next_of`,
  `mate_of`, `loops_of`. `outline.rs` has its own `start` and closures for the
  rest, and `shell.rs:3241` has `face_across`. The PR says "carried over in part".
  Three files of one module still walk a loop in three vocabularies.
- **s3 (Q5), sure.** `square.rs:17` "How deep it goes shows in no" answer. It
  shows in m3 and m4, where the depth decides whether there is a body. The
  sentence is the argument for the second way, so a reader will build on it.
- **s4 (Q4), sure.** The module doc of `shell.rs`, step 1, still says that a
  designated face "stays where it is", and so does `moved_walls_cross` ("a
  designated face stays where it is and the walls run up to it, so the walls read
  here are the result's", near `shell.rs:6197`). The second way moves it, and the
  cut then adds strips that are no wall's offset. m7 follows from that premise.
- **s5 (Q1), sure.** `square.rs:405` `turns_with` and `square_end.rs:80`
  `square_end` both match surface against carrier. A torus's circle is read twice,
  as `CircleTurns` and as `TorusParallel` or `TorusMeridian`: one fact under
  three decision names.
- **s6 (Q3), sure.** The band row for a ruling cannot fail at the ε that the suite
  runs at (m10). It shows the class: rows whose subject lives at another ε.
- **s7 (Q7), likely.** `square.rs:1285` `strips` is over 200 lines under
  `#[allow(clippy::too_many_lines)]`, with tuples built up as outputs. It is the
  hardest function in the file to check, and it is the one that writes topology.
- **s8 (Q1), sure.** The rounded box, face-by-normal and volume helpers are copied
  across the three new test files.
- **Q6:** the new definition is an improvement: no end leaves the body, and a class
  of checks went with it.

## Executed
At 1e-9 in debug unless said. All 16 rows of `shell_square_ends.rs` (three ε) and
14 mutants of them (`starts`, `foot`, `ruling`, `one_surface` at three ε). 168
hand-made shells at three ε. Random: `general` 450 and `frustum` 300 openings at
three ε, and both with the second way forced; `general` with the first way forced;
`many` 180, part of a second run; `sets` 320; 180 with cuts, unions and second
shells. Main's build of the same probe over 1,070 openings and the hand-made cases
(checksums differ). `a_square_shells_names.rs` and a names probe.

## Not executed
- **topo's own unit rows, not built by rule.** Expected: `square_end.rs`'s five rows
  pass, and a lean flipped there reddens
  `a_circle_ends_in_a_plane_a_cylinder_or_a_cone`; the interval cavity gate passes.
- `a_square_opening_reads_back.rs` (STEP), the interval lane, a release build and all timings, the viewer, Python, the tour,
  the workspace suite, clippy and rustdoc.
- Two solids, a boss under a mouth, mesh checks, an arena-order test of my own.

Time: 00:59 to 02:44 UTC on 2026-12-30. Tokens (input, output, cache write,
cache read): missing.
