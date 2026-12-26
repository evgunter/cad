# Review of PR 11639: a swept pipe is cut, drilled and split anywhere across its joint

**Verdict: NOT-MERGEABLE-AS-IS.** Head `8678d38e87`. The split half (`EdgeCurveSpec::placed`) held up
under everything I tried. The Boolean's half (`describe_edges`) leaves bodies
with edges that main joins, against DESIGN `[topology.conventions]`, maximal edges.
The fix looks small, and the rest can land as it is.

"Main" below is `261d6812d4`, the PR's base ref; the merge base is `f30eea0b35`.
"Control" is that main plus the PR's `geom-brep` and `topo` diff without `ops.rs`.

## MAJOR 1: a smooth joint cut and united stays cut (sure, demonstrated)

A square bar swept straight and round one bend, cut lengthwise by a box and
united with the piece cut out:

| | main | control | PR |
|---|---|---|---|
| bar as swept | F8 E18 V12 | same | same |
| cut, then united | F8 E18 V12 | F8 E18 V12 | **F8 E20 V14** |

The same at 1e-9, 1e-6 and 1.37e-12 on the PR and the control. A rounded bar
gives E38 V24 on main and E40 V26 on the PR, for two cuts in both operand
orders. The extra vertices have valence 2, on the plane/cylinder joints. The
volume is right, and a later cut carries them on (E32 V22 against E30 V20).

*Why.* `describe_edges` re-describes the boundary of the glued walls. Main
restated both pieces as a `TangentIntersection`, which `edge_join::joinable`
takes. The PR leaves both a shared row, which is an `Intersection`. `joinable`
reads every `Intersection` as `Locus::Transverse` and joins it only where the
surfaces are transverse at the vertex. So **no smooth shared row can ever be
joined**.

*Why nothing says so.* Tier 3's check 11 (`joinable_at_rest`) asks the same
predicate, so `validate_geometric` passes the body. The PR's table says of the
Boolean's join, "no body I built reaches it with a shared row": for a smooth row
none can. Its unit test uses a cylinder and a ball that cross.

*Witness.* `a_square_bar_cut_and_united_is_the_bar_again` in `probes.patch`,
0.1 s: green on main and the control, red on the PR.

*Two ways out.* Keep the row only where the tangency has no certificate, or
teach `joinable` a smooth row. The first alone would still leave a torus joint
unjoinable, once the elbow unions of the PR's last section build.

## MINOR 2: `face_loop_joints` now calls those smooth joints corners (sure, demonstrated)

`topo::face_loop_joints` is public. `loop_joints::wedge_of` answers `Corner` for
every `Intersection`, with no margin read. After the same union, main reads the
square bar's four smooth joints as `Tangent` (24 corners, 4 tangents, none
wrong). The PR reads none as tangent: four are wrong, and two faces refuse at the
extra vertices. In the draw 30
bodies differ from main in what their joints store, with an equal census; on the
D-shaped pipe a right `Tangent` becomes a wrong `Corner`.

The reader's fault is older: a freshly swept bar reads wrong on main too. The PR
takes away the restatement that hid it after a Boolean. I found no caller outside
tests today, hence MINOR. The module's text ("a transverse `Intersection` (a
crease, no margin read)") is false for a touching row. It wants a fix here or a
row.

## NOTES

3. **`placed` replaces an image; it does not check one** (sure, read). For the
   closed-form images a shared row holds, `placed_again` derives from the
   carrier, the span and the wall, and reads nothing of the stored image. So a
   wrong stored row on the right carrier would be repaired and not refused. That
   is harmless at the three doors, whose parents are certified, and the result is
   a true row. But "a truly wrong row still refuses" holds of the certificate and
   not of a spec that went through `placed`.
4. **The axial offset still keeps a moved edge's old image** (likely, read only).
   `offset_axial` goes through `offset_restate::repin`, which clones a row over a
   new interval. I built no axial solid with a smooth row whose arc moves. The
   planar and draft doors hold lines only. The general door (`replace_face`)
   states a witness for a moved wall. 243 shell runs on the PR gave no row refusal.
5. **An existing red, not the PR's** (sure): the mirrored `three-l` pipe of my
   draw does not validate, on main and on the PR alike. I did not look into it.

## The claims

1. **`describe_edges`**: falsified, MAJOR 1 and MINOR 2. No untrue row found: over
   every result, each shared row names its edge's own two surfaces, its ends are
   on the vertices, it lies on the carrier at nine stations on both walls, and it
   is not a turn away from its placement.
2. **`placed`**: held. 1103 splits of the rows of 14 pipes, each also mirrored,
   moved and read back, at drawn places and with a child's middle on multiples
   of a quarter turn: none refused, none failed the check above. Rows on both
   directions of travel are in; edges over half a turn only on the D-shaped pipe
   and in the author's flats. A one-edge whole-turn row was not built. See note 3.
3. **Doors**: the split, the join and the re-anchor are placed. See note 4.
4. **Nothing lost**: no body of main's was lost and no volume moved. The census
   moved in MAJOR 1 only. Numbers below.
5. **Tests**: they can go red. On the control the either-half table fails with the
   refusal that the body names, and the other three pass, as they should. The
   placing-removed run I did not repeat; the draw's 248 refusals on main that now
   build show the same defect. Costs here: 2.7, 15.4 and 28.5 s against entries
   of 2.8, 15.3 and 33.4 s. The fourth test costs 0.11 s and needs no entry.

## What I ran

**The draw** (`probes.patch`): 11 bodies (elbow, two three-leg pipes, hollow,
D-shaped, slot, rounded bar, capsule, rounded cylinder, two filleted), each as
built, mirrored and read back from STEP. Ten tools (boxes, tilted boxes, drills,
another elbow, a torus). Cut, met, united, cut a second time, cut out and united
back, and shelled.

| ε | cases on both trees | equal | refused, now builds | built, now refuses | volume moved | census moved |
|---|---|---|---|---|---|---|
| 1e-9 | 2256 | 1952 | 248 | 0 | 0 | 4 |
| 1e-6 | 720 | 583 | 95 | 0 | 0 | 4 |
| 1.37e-12 | 714 | 587 | 103 | 0 | 0 | 4 |

The rest differ in what an edge stores or in which refusal they give. 522 sums of
parts against wholes on the PR at 1e-9 agree to 2e-6 m³, as do 180 and 187 at the
other two. The other two ε ran on the elbow, one three-leg pipe, the slot and the
rounded bar, without the shells. My 25-minute limit cut short the hollow pipe's
draw at 1e-9 and, at 1.37e-12, the elbow's and three-leg pipe's on the PR and the
rounded bar's on main; their last cases were not compared.

**`geom-brep`'s own tests** of the certificate, descriptions, row contact and
images, which the PR had not run: 710 pass, none fails. The rest of its suite was
not run. The author's four tests pass on the PR at 1e-9.

**Not run**: topo's and sweep's suites, other scalars (`Interval`, duals), the
demos, and the author's suite at 1e-6 and 1.37e-12.

## Style

Questions exercised: Q1 to Q8. The first two matter most.

- **S1 (Q4, sure).** Three texts still state the old premise: `describe_edges`'
  doc ("definitely smooth ⇒ the must-carry rule"), `loop_joints`' module doc and
  `JointRead::Stored`, and `edge_join`'s module doc, whose list of joinable loci
  has no place for a smooth row. The last two are the code of the findings above.
  The class is every reader that takes `Intersection` for "crosses"; I skimmed the
  matches in `topo/src` and saw these two act on it.
- **S2 (Q2, sure).** "So every door that moves an edge's interval places the row"
  (`placed`) is an invariant kept by hand. `CurveSelector::repinned` calls itself
  the one door for a moved interval and now needs a second call after it. Three
  callers make that call, and `offset_restate::repin`'s other users do not. The
  PR's own table has doors that do not place, so the sentence is untrue today.
- **S3 (Q1, likely).** Placing an edge's stated images over its span is written
  twice: `EdgeCurveSpec::placed` and `mirror::place_stated_images`, each with its
  own rule for which images qualify.
- **S4 (Q7, likely).** The new arm in `describe_edges` matches `Structural(_)`,
  while its comment argues from a shared row. A second structural form would be
  kept without anyone deciding so.
- **S5 (Q2, likely).** That comment gives a torus as its reason, and the arm keeps
  every smooth row, among them those whose tangency certifies. MAJOR 1 lives in
  that gap.
- **S6 (Q3, likely).** The join's unit test compares `Debug` strings of images, and
  gets its images from `placed_again` on an unrelated `iso_column`. It checks that
  the door calls the derivation, on a pair no reported defect has.
