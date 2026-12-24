Review report, PR 10395

Review report, PR 10395 (head a202aef91d)

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate, no lost body and no hidden crossing. The fixes concern a slow row, a guard no row holds, and text.

## What I ran
- **Oracle, own code.** 160,000 drawn cell pairs, half at ε 1e-9 and half at 1e-12.
  - Faces: star-shaped, reflex, hooks that leave and come back across the other plane, holes, and faces passing the vertex twice. Some had a second shared vertex, two keys at one point, or ties.
  - Tilts 1e-9 to 1.5 rad, sizes 3ε to 10 m, frames up to 50 m off, lifts 0.05 to 30 ε.
  - Common runs were computed in exact rationals on the stored doubles.
- **Oracle result.** About 25,000 pairs share a run inside both cells. `to_vertex` certified 64 of them, all with a lift between 0 and ε. It certified none with lift 0 or lift above ε. It also certified about 29,000 pairs with no run that their own cells split, so it answers often.
- **Oracle check.** Two breaks gave wrong certificates: grown boundary not read afresh (26), and corner lift unread (25).
- **topo fast set** (ci profile, default ε, my instrumentation in): 6,020 passed, one of them my scratch row. At each split that `to_vertex` certified, I also asserted that `shown_to_cross` finds nothing. It never fired.
- **144 selected topo tests, slow ones included, growing on and off.** Three fail both ways: two `a_keel_on_the_floor_subtracts_as_a_slit` rows and `asymmetric_keels_subtract_as_a_valid_slit`. I don't count them.

## Claims
1. **Holds, with NOTE 5.** The farthest conceded point was 0.46 of ε over the lesser sine (pinched faces left out of this measurement).
2. **Holds** for straight-edged faces.
3. **Holds.** The guard itself is untested (MINOR 2).
4. **Holds** on the oracle.
5. **Holds.** By inspection, a conceded pair lies within ε on one side, so it cannot show a point clear by the band on both.
6. **Holds** by inspection. The hull takes the enclosure's ends, and uncertified or non-finite values return `None`. Frames 50 m off gave no miss.
7. **Fast set: cheap.** 1,182 asks, 28 answers, 0.03 s in all. For the bad case see MINOR 3.
8. **Holds** by inspection. `on_grown` is the old `strip` body, in the same order and with the same early exit.
9. **Mostly.** The body's breaks go red as it says, but see MINOR 2.
10. **See** MINOR 1, 3, 4 and 6.

## Findings

**MINOR 1. The PR changes what an existing slow row reads, and neither re-pins it nor mentions it.** `crates/topo/tests/a_thin_faces_middle_is_read_as_its_strip.rs:36-37`. Sure, run.
- `the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer` pins both unions at `Depth`. They are the same corner's unions that this PR frees.
- It is red at this head, reading `Embedded` for both; at 1e-6 and 1e-12 it is red too (I read no verdicts there). It is already red without growing (`Uncertified … Departure`), so this is not a new red.
- Two open rows track that red: `work/green/main-red-the-corner-bodies-unions-refuse-uncertified-…` and `work/oneround/main-red-the-thin-faces-corners-rows-read-departure-…`. Both now describe a refusal that is gone.
- The row's doc (the unions "reach the depth floor") is also false now.
- The body says "Not run: the slow sets", but not that a row pins these bodies.

**MINOR 2. No row holds the check that only one vertex is shared.** `injective.rs:2729`; `to_vertex_rows.rs:281`. Sure, run.
- I weakened `near.vertices == [v]` to `contains(&v)`, and all four rows stayed green. The oracle found no wrong certificate either (40,000 pairs), so it looks like a second line of defence.
- The row is named `…_is_not_asked`, but it asserts only `None`, which "asked and not certified" also gives.
- The body admits this for the shared edge, not for the vertex.

**MINOR 3. On a body it never answers, it adds about a quarter to the time.** `clearance.rs`, the new `to_vertex` arm. Sure, run.
- I ran `the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` for 300 s. It asked 879,726 times, answered none, and spent 61.5 s in `to_vertex`, about 70 µs an ask. My logging inflates the remainder, so the true share is higher.
- The tracker already has this row at about 4,900 s on main.
- The body reports splits only, which cannot show this. The cost should be stated there, and in `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md`.

**MINOR 4. The README's *Not yet* has no tracker link.** `crates/topo/README.md:770`. Sure, inspection.
- CLAUDE.md asks for one, and the section's other *Not yet* marks carry one.
- The gap is recorded only under "Not covered" in this PR's own row, which closes with it. So non-planes, and pairs that share an edge elsewhere, would have no open row.

**NOTE 5. "Asking from more cells concedes no more" is true of where a point can lie, not of which bodies pass.** `injective.rs:2704`. Sure, run.
- In 27 pairs the original cells split, the cells hold a real common run, and the grown pair is certified. One runs to 3.3 mm from the vertex, at 2.6e-7 rad and a lift of 0.3 ε.
- This is the module's existing concession. But a body that used to refuse there can now read `Embedded`, and the body's "cannot hide a crossing" paragraph could say so.

**NOTE 6. Two comments in `clearance.rs` are behind the code.** Sure, inspection.
- Line 4020 says a routed pair "is asked twice"; a vertex-only pair is now asked on its own cells and then grown.
- Line 9653 lists what the certificate does and leaves out growing to a vertex.

**NOTE 7. Curved edges on a plane face are untested.** `to_vertex_rows.rs`. Sure that no row there has one, inspection.
- The doc of `to_vertex` relies on `present_cut_corner`, which declines two straight edges. Every new row, and my oracle, is straight-edged.
- "Not covered" does not say this.

**NOTE 8. The new body row skips empty results.** `a_corner_reads_only_its_own_sectors.rs:296`. Sure, inspection.
- An op that regressed to `Empty` would pass, while the body calls these "six real results".

## Ratings
- **Idiom and structure: 4.** `on_grown` is a clean shared core and `to_vertex` is short. It loses a point for the duplicated alias and hull code.
- **Test quality: 4.** The rows hold what matters most: growing, the fresh read and the corner's lift. The search row is a real oracle. It loses a point for the unheld guard and no curved edges.
- **Honesty of docs and comments: 4.** The soundness argument and the concession are stated plainly and matched what I measured. It loses a point for the unmentioned slow row and the unreported cost.

## Style
- **Q1, matters most.** `type Rect` (`injective.rs:2736`) is a second name for `ChartRect` (`:9026`) in the same file. `strip_rect`, `Piece::rect` and `Piece::grown` still spell the tuple out. Sure.
- **Q1.** `vertex_rect` and `strip_rect` (`:2741`, `:2758`) both hull a rectangle with chart points. They spell the certified-and-finite check two ways, so they can drift. Sure.
- **Q1.** The new body row and the row in MINOR 1 ask the same question of the same corner's bodies just under the same offer. Each has its own copy of the pair budget and the child-process harness. Likely.
- **Q2.** The doc on `to_vertex` is about twice as long as its code, and partly repeats the module docs' concession. Unsure that it matters.
- **Q3.** See MINOR 2 and NOTE 8.
- **Q4.** See MINOR 1 and NOTE 6.
- **Q6.** See MINOR 4.
- **Q7.** `near.edges.is_empty()` in `alone` can never be false, since `to_vertex` returns early on any shared edge. Sure.
- Q5 and Q8: read, nothing to add.

## Not checked
- sweep: not built, since the PR adds no row there. So the cup, the pierce, the prism and the shallow crossing are unverified.
- The body's tables of 59 tests, and its 40-digit check of the freed bodies.
- topo's fast set at 1e-6 and 1e-12, and most of topo's slow set.
- The merged gate's branch, clippy, rustdoc and the gate scripts. `work.py lint` is clean.
- Plane faces with curved edges.
- My oracle asks single cell pairs, not the whole walk.
