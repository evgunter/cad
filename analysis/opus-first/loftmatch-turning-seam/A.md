# PR 10888, Review, frozen head `cab5c47848`

**Verdict: APPROVE-WITH-FIXES.** Turns are found, placed, cut and measured correctly
everywhere I could check them independently. The fixes are MAJOR 1 (a crossing body builds
where the PR says a fold refuses; main builds it too) and MAJOR 2 (matches are offered that
do not build).

Branch `loftmatch/turning-seam-review-X`; the only changes are
`crates/step-import/tests/review_turned_seams.rs` and its two lines in `tests/all.rs`.
Rows ran on the hosted `probe`. I did not look up a hosted gate run on the head.

## Findings

**MAJOR 1. A fold in the last 1/1024 of a strut builds, whole and silent, as a body whose
walls pass through each other.** DEMONSTRATED, red row `a_fold_beside_a_walls_point_is_refused`
(`review_turned_seams.rs:606`).
- Input: foot `(0,0),(2,0),(2,2),(-3,2),(0,-1)`, head `(1,1),(-1,1-2·by),(-2,0),(1,-1)`,
  height 1, v-degree 1, struts foot `[0,1,2,3,4]` to head `[0,0,1,2,3]`.
- `by` >= 1e-3 refuses as a fold. `by` = 9e-4, 5e-4, 1e-4, 1e-5 and 1e-6 all build. Tier 3
  and the census both pass. At 9e-4 the slice crosses itself by 4.05e-7, 400 times the default
  ε. Scaled by 50 it also builds. The same at ε 1e-6 and at the least ε.
- **Main builds it too** (`da1eed6f35`, run at 9e-4, 5e-4 and 1e-4), so this is no regression.
- What is this PR's is the text. The body says "Where the walls do not lie flat, the loft still
  refuses", and "Nothing false is claimed of it" of a *turn* there. `crates/sweep/README.md:178`
  says the same without limit, and `work/loftmatch/tier-3-passes-a-fold-once-its-edge-is-cut-there.md`
  says "Not the loft". `only-a-lofts-edges-end-where-their-faces-turn.md:29` files the undecided
  end for a turn only. README:155 does say that nothing checks walls keep clear of each other.

**MAJOR 2. `WallsFold` offers matches that do not build.** DEMONSTRATED.
- *A wall folding through a cap*: all 38 such refusals among 500 random circle elbows offered a
  match, and all 38 offers refuse, again as a fold through the cap (at ε 1e-6 and the least ε).
  Red row `the_match_an_elbow_is_offered_builds` (`:575`). The cause there is the cap's tilt,
  while `opposed` and `join` (`crates/sweep/src/loft/turning.rs:227`, `:260`) read the
  sides' directions whatever the edge is.
- *Three sections*: at v-degree 2, 7 of 50 offers refuse with `WallsFold` in the other pair
  (seeds 1000053, 1000091, 1000109, 1000126, 1000235, 1000238, 1000249); at v-degree 1, 1 of 22
  (seed 1000109). `join` looks at one pair and one loop. The fuzz rows print these and do not
  assert them.
- *Two sections*: all 28 offers build.
- `crates/sweep/README.md:183` says it "names a match that builds". The only test of an offer,
  `a_fold_and_a_pinch_refuse_and_offer_a_match_that_builds`, has two sections and no cap.

**MINOR 3. A cut can leave a piece that turns, and the loft then refuses in the old
`MixedDihedral` words.** DEMONSTRATED, red row `a_piece_that_a_cut_leaves_does_not_turn` (`:650`):
a plate with a hole, three sections, v-degree 2. The strut turns flat at 1.3/1024 of its first
slab (confirmed in exact rationals from the two nets) and again at the middle section. The
finding is on the piece 0 to 0.4333, between 1/1024 and 1/512. By inspection,
`crates/topo/src/crease_run.rs:128` reads the whole edge once and never reads the pieces, whose
finer reading decides the first turn. It was 1 of 78 lofts that main refused so. The same
section as a plain outline builds; I did not find out why the hole matters.

**NOTE 4. A flat turn close to a pinch refuses in unrelated words.** DEMONSTRATED (probe, row not
kept). Rectangle to circle at -1e-6 degrees and 90+1e-5 degrees gives `NotFinished`
`JoinUndecidedAtRest`, "whether two edges meeting at a vertex on one curve are one edge is
undecided", while phases nearer the pinch build. Within about 3e-7 degrees it is `TurnUndecided`.

**NOTE 5. Tied names on an ordinary vase.** DEMONSTRATED (document probe, row not kept).
Rectangle 40x30, circle r 8, rectangle 30x40 at z 0/10/20, v-degree 2, -20 degrees: each seam
turns four times, and its `Turn(Convex)`, its `Turn(Concave)` and its middle edges are tied.
`crates/editor-core/src/names/README.md:248` says so; the PR body does not.

**NOTE 6. "The others in order round from there"** (`crates/sweep/src/strut.rs:813`) is ambiguous
when one outline is drawn clockwise and the other counterclockwise. BY-INSPECTION.

**NOTE 7. The pair named can be a guess.** `worst_pair` (`turning.rs:215`) names the most opposed
pair, not the one holding the fold, and falls back to `along.slab`, which is pair 0 when every
wall spans all sections. BY-INSPECTION; in the ruled fuzz the right pair was always named.

## Claims

1. **Falsified at an edge's end, held elsewhere.** MAJOR 1. Every fold and flat turn in 800
   random stacks and 500 elbows agrees with an oracle of blended slices.
2. **Held**, with MINOR 3. Counts, senses and places (< 1e-9) agree with the slices at ε 1e-9,
   1e-6 and 1.37e-12. One turn at 0.00096 was left whole, as disclosed. Smooth circle-to-circle
   seams, r 0.01 to 100, are never cut at any ε.
3. **Held** for what I ran: stacks with holes and arcs at both degrees, and elbows with turned
   rims all finish, and the elbows pass the census. "Untouched on refusal" is by inspection: all
   changes are read before the first split.
4. **Held.** Volume agrees with the slices. Of 300 lofts compared with the merge base, 142 build
   on both with identical volume and area, 76 go from `MixedDihedral` to built, 1 to `WallsFold`,
   1 stays `MixedDihedral` (MINOR 3) and 80 refuse as before.
5. **Held by inspection only.** A contradiction becomes `Uncertified`, never `Embedded`. Taking that
   away goes unnoticed by the rows I ran.
6. **Partly tried.** Names are unique on once- and twice-turned seams; NOTE 5 for four turns. The
   refusal of a stored name was read in `resolve/mod.rs:1867` and not run. Old files not tried.
7. **Falsified for the offer** (MAJOR 2). Author's sections and sides are right, a clockwise base
   included. No panic in any run.
8. **Partly tried.** A Boolean cut through a turn vertex works; fillets of a rim and of both
   pieces, and a shell, refuse typed. Mesh and STEP were left to the author's rows.
9. **Held by inspection.** The change to `contact.rs` is a split with no reading altered that I saw.
10. **Falsified in part**: 10 of 16 planted faults survive the rows run; see Planted faults.
11. **Falsified in two sentences** (MAJOR 1), and silent on MAJOR 2, MINOR 3 and NOTE 5.

## Planted faults

Run over geom-brep `contact::`, sweep's turning, pinned-corner, refined-arc and corner-wall rows,
and editor-core's `a_documents_loft_holds_its_match`. A survivor here may be caught elsewhere.
Sixteen faults, one at a time.
- **Caught (6)**: opposed normals read as flat; a pinch skipped; the worst offer picked instead of
  the best; `Turn` names swapped; a turn's sense flipped; the old contradiction rule put back in
  `held_to_turns`.
- **Survived (10)**:
  - `held_to_turns` ignores a contradiction (`crates/topo/src/injective.rs:26139`). This one guards
    against a false `Embedded`. I did not run topo's own certificate rows or
    `self_intersection_proves_injectivity`, so whether they catch it is open.
  - `worst_pair` always answers `along.slab`; a strut's sides are read at the wrong ends. No row
    holds the pair over three sections, or the ends.
  - The `SETTLED` check is off (`crates/geom-brep/src/contact/change.rs:207`). The row
    `a_sign_that_jumps_at_a_knot_is_refused` says it is red if a jump is given a place, and stays
    green, so another check refuses its input.
  - A parted junction's pieces are not restated and leave `one_wall_junctions`
    (`turning.rs:98`), so that arm is untested in these rows.
  - An undecided normal ignored; the two backward-span rules off; the one-way shortcut off; no last
    step to the root. Some may change no answer; I did not separate them.

## Deviations from the spec

- Reported: turns in the last 1/1024 stay whole; analytic pairs are not read; other doors do not cut.
- Silent: folds in that stretch build; cap and three-section offers can refuse; pieces are not re-read.

## Ratings

- Idiom and structure: 4. One operation cuts, and the loft only asks (`crease_run.rs:128`).
- Test quality: 3. The body rows use independent areas, but no row tries an offer at a cap or over
  three sections, or a fold at an edge's end, and 10 of 16 faults survived.
- Honesty of docs and comments: 3. Limits are filed carefully, but README:178 and :183 overstate.

## What using it showed

A turned duct, elbow or vase now simply builds, and refusals name the author's own sides. The
awkward part is the advice: on a tilted elbow it sends you to write struts that refuse again, and
the second refusal blames two sides rather than the tilt. No fillet or shell of a turned body
I tried went through.

## Style

Exercised: Q1 to Q8. The first three matter most.

- **S1 (Q5), sure.** `crates/sweep/src/strut.rs:389` and `turning.rs:3`. "The match is what joined
  sides that run apart" is said of every fold, but a cap fold comes from the cap's tilt. One
  variant carries two causes. The class is a refusal whose recourse is computed without asking
  which edge refused.
- **S2 (Q3), sure.** `a_seam_that_turns_is_two_edges.rs:385`. The name promises an offer that
  builds; its premise leaves out both cases that fail.
- **S3 (Q3, Q5), sure.** `a_seam_that_turns_is_two_edges.rs:350`. "Is cut or left open" covers a turn
  at the end and never a fold, the case where being left open is not harmless.
- **S4 (Q4), likely.** `crates/sweep/src/loft.rs:236`. `one_wall_junctions` is documented "in the
  order the loft describes them", but `turning.rs:97` removes a parted entry and appends its pieces.
- **S5 (Q7), likely.** `turning.rs:69`. Every parted edge scans all seams, joints and rims for the run
  whose first piece it is, though `Along` already says where it lives.
- **S6 (Q2), likely.** `strut.rs:419`. The paragraph on why `WallsMeet` is not carried to the façade is
  longer than the type and is kept in step with a script's table by hand.
- **S7 (Q7), unsure.** `strut.rs:404`. `pinched: bool` restates `ChangeKind` with one case dropped.
- **S8 (Q1), unsure.** `crease_run.rs:99`. The Display of `PartingRefusal::NotFlat` says again what
  `WallsFold` says for the loft.
- **S9 (Q8), unsure.** `editor-core/src/resolve/mod.rs:1867`. Offering a line's pieces now applies to
  every edge name, not only a loft's; I saw no row for another door.
- **S10, sure.** `crates/geom-brep/src/edge_wedge/change.rs:63` and
  `a_seam_that_turns_is_two_edges.rs:620` are overlong unwrapped doc lines.
- **S11 (Q6), likely.** `turning.rs:309`. `ROOM = 0.05` has a reason but no row that goes red if it is
  wrong. The deviations the PR discloses are each filed.

## Housekeeping

I saw nothing of the other lane. My processes are stopped, and my extra worktrees and build
directory are removed. Three rows on my branch are red by design: those of MAJOR 1, MAJOR 2 and MINOR 3.
