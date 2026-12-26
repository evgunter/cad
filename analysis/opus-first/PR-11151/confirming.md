**SILENT OVERLAPS ARE CONFIRMED AT 1062f5570, FROM TWO CAUSES. In the first, `beside::no_deeper` says "clear" of a plain slab running through a chamfer's fill, at the kernel and through a document, at f64 and Interval. In the second, small pieces inside what a turn of two base edges adds are never read.**

# Confirming review of PR 11151 at 1062f5570

**Verdict: NOT-MERGEABLE-AS-IS.** MAJOR 1 has a small fix, which I tried. The cause of MAJOR 2 still has to be found. I found no false certain overlap, and the fix pass cures nearly everything in the two earlier reports.

## New findings

### MAJOR 1. `no_deeper` reads the wrong corners, so a true overlap goes unsaid
`crates/sweep/src/blend/reach/beside.rs`: `sides` (line 86) and `no_deeper` (line 229). DEMONSTRATED, sure.

- **Cause.** `sides` stores each straight edge's run in the edge's own direction (`t0` to `t1`), not the direction the cycle walks it. `no_deeper` then takes the first end of each run as the face's corners. Where an edge runs against the walk, one corner is counted twice and another is lost. The hull is too small and the face can be read as clear.
- **Smallest kernel scene.** An L with its inner edge chamfered at 0.5, and a slab 0.05 thick across the corner, z from -3 to 1.2.
  - Nothing is said for any of the four starting corners of the outline.
  - The shared volume goes from 0.0475 to 0.0600, so 0.0125 of new overlap is silent.
  - Probe: `fuzz::a_tall_slab_across_the_corner_is_said`, 4 of 96 scenes silent.
- **Through a document.** `confirm_a_tall_slab_across_the_corner_is_said` in the editor suite gives no overlap and nothing undecided for 2 of 32 scenes, the same at f64 and Interval. Both are chamfers.
- **In random scenes.** 25 silent of about 10,000 sampled true overlaps, over 17 kinds of host. They cover fillet and chamfer, one crease and several, corners, pockets and oblique cuts.
- **Fix tried locally, not committed.** I swapped the run's ends where the half-edge is not the edge's `he_plus`.
  - Of the 25 silent scenes, 24 are then said; the last is MAJOR 2.
  - The kernel and document slab probes pass.
  - The 89 sweep rows and 27 editor rows that I ran stay green.
- **No row in the suites I ran catches this.** They are green with and without the fix, so it needs a row of its own.

### MAJOR 2. Part of what a turn adds is outside what the reach reads
`crates/sweep/src/blend/reach.rs`: the reaches of a turn of two concave base edges. DEMONSTRATED that it is silent, sure. The cause is not established.

- **First scene.** Seed 3, host 5, chamfer, k 63: a small wedge past the ends of both creases, where two chamfers of 0.1 meet at plan angle 1.024. The shared volume goes from 0 to 6.2e-7, about the wedge's size, and nothing is said.
- **Survey.** `small_cubes_in_a_turns_mitre_are_said` places cubes 0.004 wide with all 8 corners inside the added material. 14 of 508 are silent:

| Plan angle | Chamfer | Fillet |
|---|---|---|
| 0.95 | 2 of 57 | 2 of 47 |
| 1.024 | 1 of 55 | 0 of 45 |
| 1.3 | 1 of 52 | 0 of 46 |
| π/2 | 0 of 55 | 0 of 45 |
| 2.0 | 6 of 56 | 2 of 50 |

- **It is not `no_deeper`.** The angles I re-ran (0.95 and 1.024) stay silent with MAJOR 1 fixed, `no_deeper` switched off and the cell walk made to certify nothing. So those faces never reach the reading.
- **Likely cause (unsure).** That material lies outside every `Stretch`'s box, so "`bounds` enclose all a band may add" would be false near a turn's vertex. `straight_reach` is unchanged from the merge base, so the gap may be older than this PR. If so, it could also hide a feature of the piece itself. I did not test either point.

### MINOR 1. Six planted faults survive the rows I ran
DEMONSTRATED for the rows I ran (89 sweep, 27 editor), sure. Other suites may catch them. 24 faults were tried and 18 turned a row red. The survivors:
- `added_points`: a containment that does not read, or reads on the boundary, is dropped instead of said undecided.
- `added_points`: the `request.leaves` check is dropped for a piece that holds the fill.
- `no_deeper`: only the outer cycle is read, so windows are ignored.
- `no_deeper`: the guard for at most one round bound is dropped.
- `point_within`: its set-in is made -1e-3, so a place 1e-3 outside counts as within. This one bears on false certainty.
- `place_in_added`: the "`Out` of the source solids" check is dropped. This one bears on false certainty too.

### NOTE
- 51 certain findings in the random scenes are neither proved nor disproved by my oracle. The Boolean gave no volume, or the request also removed material. I found none to be false.
- R1's `random_boxes_are_said_as_sampled_points_say` still fails on one scene: a box near a post's curved foot is said undecided twice. That is allowed.

## The earlier findings

| Finding | State | Basis |
|---|---|---|
| R1-M1, R2-M2: two bands reaching one third piece | cured | both reviewers' probes and the new row pass |
| R1-M2, R2-M3: a corner the request takes off | cured | probes pass; the new row goes red without `leaves` |
| R1-M3, R2-m1: a piece at rest in the fill refuses | not cured, now disclosed | 3 flush scenes still refuse `ContactCarry{Stale}`; README line 492 and a P1 row say so |
| R1-M4, R2-M1: red slow rows | cured where run | 8 of the 9 rewritten rows are green; `band_concave_bar` read, not run |
| R1-m1: another piece's band refuses | cured | probe passes |
| R1-m2: plain overlaps only undecided | cured for flat work | on L and notch hosts, 94 of 96 deep overlaps are certain (R2's generator) |
| R1-m3: convex fillet adds undecided rows | not cured, now disclosed | body read |
| R1-m4: a touch also said undecided | cured | flush-on-the-strip row passes |
| R1-m5: the draft door | disclosed | tracker row read |
| R1-m6: Python cannot tell an added overlap | cured | by inspection: `added` field and a test |
| R2-m2: pins given up | cured | by inspection |
| R2-m3: branches no test reaches | cured | band-on-band, `of_member`, family, dropped-undecided and skipped-`place_in_added` faults all go red |
| R2-m4: text and surfaces unpinned | cured | by inspection |

## The claims

| # | Result |
|---|---|
| 1 | **Falsified** by MAJOR 1 and 2. About 15,800 piece pairs, 4,000 scenes. Interval only through documents |
| 2 | **Held where tested**: no false certain found, 51 unproved. Near-coplanar at 0.1–100 ε, slivers and large coordinates not tested on purpose |
| 3 | **Held** outside the disclosed cases: 0 refusals in the random scenes. "Same words as the base" not re-run |
| 4 | **Held**: probes and rows, a few scenes |
| 5 | **Held** in the suite's touch scenes |
| 6 | **Held** by rows and inspection |
| 7 | Editor text held by rows. Viewer and Python by inspection only |
| 8 | By inspection only; no assertion-by-assertion run against the base |
| 9 | **Partly falsified**: the earlier survivors that I replanted are caught, six new ones are not |
| 10 | Not tested |

The body says of its random boxes "None is silent". That is true of boxes square to the L: 812 plain scenes of mine agree. It does not hold in general.

## Style
- **Q5, matters most.** `beside.rs:53`: "One edge of `face`: its straight run" does not say which way the run goes, and `no_deeper` (`:229`) relies on it following the cycle. The other reader (`:339`) treats runs as undirected segments, so one type carries two contracts. That gap is MAJOR 1. Class: an ordering that a type does not state. Sure.
- **Q5, matters.** `reach.rs:4072`: the doc of `added_points` says a piece with clear faces holds "all of the material or none". A small piece wholly inside the material breaks that whenever its faces are not read, which is MAJOR 2. Class: a proof in a comment whose premise nothing checks. Likely.
- **Q3, matters.** The flat-reading row, `a_flat_piece_beside_a_flat_fill_is_read_exactly`, uses upright prisms, and no window in it needs the inner cycles read. Reading the outer cycle alone leaves it green. Class: a row named "exactly" that covers one pose. Sure.
- **Q7.** `reach.rs` is 6,665 lines, and this PR adds 484. `beside.rs` shows the split works, but the pair bookkeeping (`Pieces`, `Neighbours`, `added_points`) stayed behind. Likely.
- **Q2.** `blend/mod.rs:38`: the added clause was spliced into the predicate list and leaves one very long line that is hard to parse. Sure.

## Branch
`bypiece/review-11151-c9f27` at `9bf1d73c00cbfbc9a7120025493c383ede8daae9`, pushed.
- The probes are in `crates/sweep/review-11151/` and `crates/editor-core/review-11151/`, each a test target named `review_11151`.
- On that branch only, I also added a `mod` line to `ops_over_an_overlapping_assemble.rs` and a `[[test]]` entry to each crate's `Cargo.toml`.
- The planted faults and the tried fix (toggle 100) are not committed. They are in `/root/.local/share/cad-work/rev-11151-c/notes/mutants-c.patch`, switched by `REVIEW_MUTANT`.
- To replay a random scene, run `one_scene_again` with `PROBE_SEED`, `PROBE_HOST`, `PROBE_ROUND` and `PROBE_K`.

My target directory is deleted.

## Not reached
- The cause of MAJOR 2, and whether the merge base has it. My last diagnostic build never got the build slot, which another agent's `rev_c` build held.
- Timing with 50 pieces, for the same reason.
- Everything marked not tested or by inspection above, and the viewer and Python suites.
- `band_concave_bar` and the rest of the sweep suite.

