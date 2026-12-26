**THE CLAIM THAT THIS PR IS NO WORSE THAN MAIN AT AN OUTSIDE CORNER IS FALSE. In 43 of 432 scenes, main refuses `FaceClearance`, and `fbecaccb7a` builds a true overlap and says nothing. The lost corner is cured, and PR 11308 plus the one arm cures the outside corner in every scene I ran.**

# Delta check of PR 11151, `1062f55701..fbecaccb7a`

**Verdict: APPROVE-WITH-FIXES, on one condition: PR 11308 lands first, with the `SideNear` arm.** If this PR lands before it, it brings new silent overlaps to main, and I would call it NOT-MERGEABLE-AS-IS.

## Old findings

| Finding | State |
|---|---|
| MAJOR 1, lost corner | **Cured.** DEMONSTRATED, sure |
| MAJOR 2, outside corner | **Not cured here, and worse than main in part** (new MAJOR) |
| MINOR 1, six surviving faults | **Four now go red, one has no effect on the answer, one is unpinned** |

**Lost corner.** Nothing is silent along a straight crease or at an inside corner:
- **Leaning slabs:** 840 slabs, plain, windowed or notched, with any starting corner, on 7 hosts with both verbs. All 798 sampled overlaps are said, and no certain one is false.
- **Random batch:** at seed 4 the only silent scene is on the host with two base edges round an outside corner.

## New findings

### MAJOR. A block standing off an outside corner is silent where main refuses
`crates/sweep/src/blend/reach/beside.rs`, `no_deeper`, and the turn's missing region in `reach.rs`. DEMONSTRATED, sure. The cause is by inspection, likely.

I put blocks 0.004, 0.05 and 0.7 wide with a corner just past both walls of a boss, blended at 0.1. There were 6 plan angles, both verbs and several turns, run at the merge base `a76b68e92` and at this head. All 432 are true overlaps.

| Main | This head | Scenes |
|---|---|---|
| refuses `FaceClearance` | says a certain overlap | 199 |
| builds | says nothing | 190 |
| refuses `FaceClearance` | **says nothing** | **43** |

- **Example.** Plan angle 1.3, chamfer, a 0.7 block 0.03 out along the bisector. It shares 1.8e-4 with the filled host and 0 before.
- **Likely cause.** Main's coarse reading of the block's face refused by luck. `no_deeper` now reads that face exactly against bounds that leave the wedge out, so it certifies "clear".
- **With PR 11308 merged and the arm added:**
  - the 319 of these 432 scenes that finished are all said for certain, and each shares more volume than before;
  - 0 of 508 small cubes are silent;
  - 208 of 208 cubes aimed at the wedge are said;
  - the 93 sweep rows I ran stay green.

### MINOR 1. The disclosure understates the hole
The tracker row, the PR body and the doc of `added_points`. DEMONSTRATED, sure.
- **"14 of 508" reads as rare.** It is every piece there: 208 of 208 cubes past both walls are silent, and 208 of 208 past one wall only are said.
- **A right angle is affected too.** The row lists 0.95, 1.024, 1.3 and 2.0. My earlier sample had simply missed the wedge at π/2.
- **"A piece wholly there" is too narrow.** A 0.7 block with only its corner in the wedge is silent. This is the realistic case: a neighbour standing diagonally off a boss's corner.
- **"Passed over in the same way, on main too"** should say that main refuses some of these scenes.
- **The limit is missing from the *Not yet* list in `crates/sweep/README.md`**, which `CLAUDE.md` asks for beside the rule. By inspection, sure.

### NOTE. The unpinned fault
- **The fault:** in `added_points`, a containment that does not read, or reads on the boundary, is dropped. No row goes red.
- **No scene found:** I tried a lofted cylinder, a loft prism and a twisted loft, each holding the whole fill. All read `In`, and the answers did not change.
- **On the boundary:** a face through that point is in the band, so it was already read and the pair is already held. I can think of no scene, and calling it unpinned is fair.

## The new rows against the faults

| Fault | Result |
|---|---|
| Windows ignored | **red**: `a_tooth_into_a_window_is_deeper` |
| One-round-bound guard dropped | **red**: `a_plate_over_a_waist_between_two_tubes_is_deeper` |
| `leaves` dropped in `added_points` | red: the cut-back block row |
| "Out of the source solids" dropped | red: the rod row and the cut-back block row |
| Depth test in `within` dropped | red: the hair-out row and six others |
| Corners taken in the edges' own direction | red: the slab row |
| Search set-in of `point_within` made -1e-3 | green, but harmless: `within` decides each place again |
| Unread containment dropped | green (NOTE) |

The two that the author had not run are the first two, and both go red as claimed. The unit row computes its own set-in, so it does not pin the caller's.

## Spot checks
- **Near-coplanar:** 108 scenes at 0.1 to 100 ε, tilts up to 1e-7, up to 900 out on each axis. No false certain, and nothing deeper than 3 ε is silent.
- **Time, optimised build, 50 pieces, three runs on a busy machine:** main 22–31 ms far and 27–35 ms near; this head 33–47 ms and 41–53 ms. That is about 1.4 to 1.7 times main, somewhat more than the body's unoptimised far figures suggest, and small in absolute terms.
- **Against `1062f55701`:** about 1,980 scenes, both corner readings switched in one build. Six answers differ. Four go from silent to certain and two from undecided to certain. No finding is lost, and face and edge counts are equal. I checked by volume the two new certain ones that had no sample, and both are true.
- **Interval:** 200 upright scenes beside an L's crease and its inside corner give the same answer as f64, none silent. The two-head comparison was at f64 only.
- **Within one solid:** nothing can have changed. The `reach.rs` diff is documentation only, and `beside.rs` is read only for another piece.

## Not reached
- The last 113 of the 432 outside-corner blocks on the 11308 merge (time limit). They are the blunter plan angles, 2.1 among them.
- Outside corners through a document, and at Interval.
- The author's long leaning row, the editor suite, the viewer and Python.
- PR 11308 itself: I checked only that it cures this.

## Branch
`bypiece/review-11151-c9f27` at `c603ce6188ee08759eb9ce31501fcdca94125195`, pushed, with `fbecaccb7a` merged in.
- The new probes are in `crates/sweep/review-11151/fuzz.rs`. The one that shows the MAJOR is `blocks_off_an_outside_corner`.
- The planted faults are not committed. They are in `/root/.local/share/cad-work/rev-11151-c/notes/mutants-d.patch`.
- The scene lists for both heads are `off_head.log`, `off_base.log` and `off_308.log` in the same folder.

My target directory and scratch worktrees are deleted.

