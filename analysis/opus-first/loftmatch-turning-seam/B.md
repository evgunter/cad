# Review of PR 10888 at cab5c47848b2

**Verdict: APPROVE-WITH-FIXES.** Findings 1 and 2 need fixing before the merge.
The geometry holds at the default ε: across some 5,000 random lofts I found no
fold built and no body that built before and changed. The feature does not work
at a dual, and the PR leaves a slow row red that it does not name.

Tests: `loftmatch/turning-seam-review-X` at `ac691d72e42`. No source file is changed.

## Findings

1. **MAJOR. A document whose loft has a seam that turns is refused at a dual.**
   `crates/sweep/src/loft.rs`, `state_junction` and its two callers. DEMONSTRATED.
   - Input: `rectangle_to_split_circle(-30)`. It builds at `f64`. At `Dual64`:
     `Loft(NotFinished { EdgeCertification { ContactTurns } })`. At -135, which
     does not turn, the two agree.
     Red: `a_turned_loft_has_its_plain_names_at_a_dual` (editor-core).
   - At the sweep door the dual's strut stays whole: turns [0,0,0,0] for
     [0,0,1,0] at `f64` and at `Interval`.
     Red: `a_turns_vertex_moves_with_the_corner_it_comes_from` (sweep).
   - Cause: a strut or interior rim is handed to `parted` only where
     `state_junction` could not store it as a row of both walls. That depends on
     the edge door refusing, and at a dual the door runs nothing past the mint
     (`EdgeCurve::attach`, `crates/geom-brep/src/certify.rs:2913`). So the row
     is always stored. A trace shows the strut never reaches `part_at_changes`.
   - The comment "a dual or symbolic build takes the same branch as its base" is
     older than this PR and false. The PR now rests on it.
   - `crates/editor-core/src/stackup.rs:705` evaluates at `Dual64` for a
     sensitivity, so one of such a document should refuse. BY-INSPECTION: I
     did not run one. The diff adds no test at a dual.
   - No regression: the base refused these lofts at `f64` too.

2. **MAJOR (a red row, not a wrong body). The PR turns a slow row red and does
   not say so.** DEMONSTRATED.
   `crates/sweep/tests/a_sliver_is_halved_across_before_its_length.rs:188`,
   `a_pinched_elbow_is_embedded_however_its_rims_are_cut`, default ε. It passes
   on `da1eed6f35` (run locally, opt 0) and fails at the head (hosted): "the
   tilted elbow", `Uncertified { arm: Departure }` for `Embedded`. It is the loss
   that the body discloses for 12 elbows, but neither the body nor the tracker
   row names this test. The body does say that the whole slow set was not run,
   so there may be others.

3. **MINOR. Beside a pinch, a fold can be read flat and built.**
   `crates/geom-brep/src/contact/change.rs:155`. DEMONSTRATED at ε 1.37e-12.
   - Input: random lofts 30 m across, near a pinch, twelve of each kind. A fold
     by 3 bands was read flat and built in 2 of 12. Flat by 30 bands, outside
     the band, was refused as a fold in 5.
     Red at the least ε: `a_fold_beside_a_pinch_is_not_read_flat`.
   - Cause: the faces are read at the end of the halved bracket,
     `directions.at(share(num))`, and the vertex is placed at the Newton step
     from it. Reading them at the stepped place makes the test pass (tried on a
     scratch branch).
   - It needs span × slope × 2⁻⁴⁰ above the band. By my estimate that is about
     30 m at the least ε and about a kilometre at the default, where I saw none.
     It is MINOR for that reach only: it is the wrong answer that claim 1 calls
     the worst.

4. **MINOR. With three sections, the match that a refusal offers may not build.**
   `crates/sweep/src/loft/turning.rs:260` (`join`), `crates/sweep/README.md:183`
   ("names a match that builds"). DEMONSTRATED.
   - Pinned input: three triangles at 0, 5 and 10. The refusal offers a match for
     sections 2 and 3. Following it with the third section left, or carried
     round, is refused again. 2 of the 9 matches do build.
     Red: `a_match_offered_between_two_of_three_sections_builds`.
   - At the default ε, of 48 three-section offers 5 build neither way and 2 one
     way only. All 5 are at v-degree 2. With two sections every offer built.
   - `join` reads one pair of sections, and only the ways at the struts' ends.
     The sentence says nothing of the other section.

5. **MINOR. A ruled vase whose ring turns goes out as STEP and does not come
   back.** DEMONSTRATED. Circle, hexagon, square, ruled. At hexagon radii 1.0 and
   1.1 (8 and 12 turned pieces) the import refuses: "the section traced from the
   old edge's middle refused". At four radii with no turn it comes back.
   Red: `a_ruled_vase_whose_ring_turns_comes_back` (step-import). A turned duct
   and a turned vase at v-degree 2 do come back. The refusal is the importer's,
   but the body says "send it out as STEP and back" without a limit.

6. **MINOR. Code that no test I ran holds.** DEMONSTRATED by planted faults, over
   the turning, pinned-corner, degree-1 and match rows of `sweep` and the two
   change tests of `geom-brep`, not the whole suite. These survived:
   - the Newton step dropped (`contact/change.rs:167`); `runs_back` dropped, or
     its panic planted, which never fired (`:148`); its reversal (`:122`);
   - the early exit `one_way` dropped (`edge_wedge/change.rs:111`), which may
     only cost time;
   - `ROOM` at -0.3, `worst_pair` answering another pair, and `opposed`
     choosing any or the least opposed wall (`turning.rs:215-309`);
   - `held_to_turns` holding to no turn.
   Caught: a fold read as flat, no pinch, no restated pieces, the two senses
   swapped, every change cut, a side held to each turn.

7. **NOTE. Building takes longer.** 400 random lofts: 354 s on the base, 888 s at
   the head. The head builds 92 more of them. I did not separate the two causes.

8. **NOTE.** `a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again` is also red
   at the head. It is main's, filed in
   `work/green/main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55.md`.

## The eleven claims

1. **Falsified in a corner** (finding 3). Else held: about 5,300 random lofts
   against a closed form at three ε, and folds up to 1e-5 rad from a strut's end.
2. **Held.** Places within 1e-9 of the closed form, several turns included. One
   miss, at v = 0.99975, inside the last 1/1024 that the body discloses. Three
   and two "no fold there" flags, at 1e-6 and the default, were my oracle's
   stations: with those corrected the default ε has none. 1e-6 was not re-run.
3. **Held**: census true on all 106 lofts that newly build. That a refusal leaves
   the body untouched is BY-INSPECTION: all changes are read before the first cut.
4. **Held.** 800 lofts, base against head: the 535 that built keep volume, area
   and counts. No panic.
5. **Held, BY-INSPECTION**: `held_to_turns` only turns a contradiction into an
   unread side, so it certifies nothing new.
6. **Held at `f64`**: a circle turned all the way round in 3° steps, level and
   tilted; each edge and vertex keeps one name, and it stays beside itself. A
   piece's name does not become the seam's. **Falsified at a dual** (finding 1).
   The names README says two turns the same way along one edge tie; I met none.
7. **Falsified for three sections** (finding 4), held for two. The sections and
   sides named were right where I read them. No panic.
8. **Partly.** Volume read on every body. STEP: finding 5. Fillet, chamfer, shell
   and a box cut at the turn's vertex all refuse, typed. The shell also refuses
   on lofts with no turn. I did not check whether the box cuts on an unturned loft.
9. **Not tested.** I read the merge's diff. It looks like a refactor.
10. **Falsified** (finding 6).
11. **Mostly true.** Not so: STEP without a limit (5), the red row left out (2),
    and "a match in order would build with room to spare" for three sections (4).

## Deviations from the spec
- Reported: the last 1/1024, dips, a jump at a knot, no fillet of a piece, the 12
  elbows, tier 3 passing a fold cut by hand.
- Silent: findings 1, 2 and 5, and the offer that reads one pair only.

## Ratings
- **Idiom and structure: 3.** One cut door for any edge and a clean `EdgeRun`,
  but `changes` repeats the reader beside it, and what is cut hangs on another
  door's refusal (finding 1).
- **Test quality: 3.** The property test and closed forms are strong. There is no
  test at a dual, and nine planted faults survive.
- **Honesty of docs and comments: 4.** The body is frank about losses and what was
  not run. "Names a match that builds" and STEP "and back" claim too much.

## What using it showed
A duct turned 30°, two vases and two elbows. Both elbows built with no turned
piece. Turning a circle through all its phases, the seam starts and stops turning
with no name moving to another edge. The document's fold refusal reads well: it names
both profiles, the two sides, and the struts to add. For three profiles it leaves
the reader to guess what to do with the third.

## Style

Questions exercised: Q1, Q2, Q3, Q5. The others gave me nothing to report.

1. **Q1, sure. Matters most.** `crates/geom-brep/src/edge_wedge/change.rs:97-125`.
   The `arm_at` closure and `one_way` loop repeat `WedgeWalk::contact_read` and
   `crossing_arm` (`crates/geom-brep/src/edge_wedge.rs:1015`, `:1066`): fold the
   chart arms, read, refine, read again. Two copies decide whether an edge is one
   crease, so a change to one can part the cut from check 4. Class: a second
   reader of one fact.
2. **Q1, sure. Matters.** `crates/sweep/src/loft.rs`, the two `if let Some(why) =
   held` blocks. "Could not be stored on both walls" stands for "may turn". The
   two agree only at a scalar that certifies. Class: a proxy for the fact.
3. **Q5, sure. Matters.** `crates/sweep/README.md:183` and `strut.rs` on `join`:
   "a match that builds", "so that no walls fold". The code checks one pair.
4. **Q5, likely.** `contact/change.rs:44` and `edge_wedge/change.rs:149` say the
   normals are "at a change". They are those at the bracket's end.
5. **Q3, likely.** `contact/change.rs:122-157`. `runs_back` is carried through
   three places, and a planted panic showed it never true in the rows I ran.
6. **Q2, likely.** `crates/sweep/src/strut.rs:419-427`. Nine lines on `WallsMeet`
   say why another crate does not list it and when to delete the text. They tell
   a reader of the type nothing about it.
7. **Q1, likely.** `crates/geom-brep/src/within_band.rs:684`. `chart_arm_over` is
   written out three times, and makes `EdgeArm` `pub` with fields only the crate
   can read (`curvature_arm.rs:133`).
8. **Q5, unsure.** Two types named `Along`, an enum in `contact.rs:710` and a
   struct in `turning.rs:39`, mean different things in one feature.

## State left behind
- **Eleven scratch branches of mine are still on the remote.** Deleting them was
  refused (HTTP 403), and I did not try another way. They are
  `loftmatch/turning-seam-review-X-` and: base2, cmp-base, cmp-head, down, faults,
  names, o1e-6, odefault, odefault2, stepped, trace. `faults`, `stepped` and
  `trace` hold source changes and must not be merged.
- My worktrees are removed, my two queued runs cancelled, and nothing of mine is
  running. I did not read the other lane's work.
- One `pkill -f "w.sh 5180"` of mine matched by pattern. It was meant for my own
  wait script, and I did not list what else it might match.
