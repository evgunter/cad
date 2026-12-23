Review of PR 10036 at 000d9b5ae3: APPROVE-WITH-FIXES. I found no false class; one MAJOR is a false `Mixed` that depends on which wall is read first.

Rows are on the probe branch (never merge). Three are red on your head on purpose: M1, m1 and m3. Line numbers are the frozen head's.

## Findings

**M1. MAJOR, demonstrated, sure. The class can depend on which wall is `plus`.** `contact.rs:2196-2270` (`cuts_along`, `nearer`).
- The body: two walls that climb together, each over a span shorter than about twice the offset between their knots, with the offset under ε. One way round it reads `Touching`; with the faces swapped it reads `Contact::Mixed`.
- Over 3,000 drawn pairs (climb 0.01 to 5 ε, offset up to 0.9 ε), about two thirds differed between the two orders. Example: climb 0.042 ε, offset -0.168 ε.
- Cause: a cut takes the second wall's *nearer* breakpoint. With the second wall behind, its climb's end pairs with the first wall's climb's start, so its climb is read beside a flat wall.
- This contradicts "breakpoints within ε are one cut" and `[intrinsic.contingent]`. `Mixed` is a decided finding, so at rest it is `MixedDihedral`. I infer from the old code that main left such a pair unread and raised nothing.
- `two_walls_breakpoints_beside_each_other_are_read_either_way_round` pins only the positive offset, so its name promises more than it tests.
- Reach is small: it needs spans under about 2 ε. I rate it MAJOR for the false decided finding, not for how often it will be met.
- Row: `a_class_does_not_depend_on_which_wall_is_read_first`.

**m1. MINOR, demonstrated, sure. The turn bound can certify a crease by proving the opposite sign.** `edge_wedge.rs`, `covers`, `carry`, `sine_reading`.
- It uses `|x|` of the stored normals and never checks that sign against the class the stations read about the edge. Its doc still says `x(s) > 0` is "read in the crease's sign".
- Flat wall, row climbing 1.8 ε over 1 µm, lines across at 45°, lean -5e-4, uncertified image: verdict `Convex`, stored sine -1.3e-3. At lean +5e-4: `Concave`, stored sine -2.3e-3.
- The verdict is right in both cases (the contact reader agrees), but in the first the proof is of something else. I tried twice to turn this into a wrong certificate and failed; both were refused.
- The *Not yet* says the bound carries the stored normals' sign. It does not say that sign can be the other one, so it is not enough. Leaving the edge unread on a disagreement would close it.
- Row: `the_turn_bound_is_not_held_to_the_stations_sign`.

**m2. MINOR, demonstrated for geom-brep's lib only, likely. The projection of an analytic face's normal has no test there that fails without it.** `dihedral.rs`, `FaceJet::normals_about`.
- With it switched off, 2,532 of the lib's 2,697 tests had finished when I stopped looking, none failing. I did not try this mutant on `topo` or `sweep`.
- My row `an_edge_that_ripples_about_a_plane_is_a_seam_to_every_station` passes on your head and fails with the mutant (8 ε, in band).

**m3. MINOR, demonstrated, sure. `nearer`'s stated reason is false.** `contact.rs:2262-2266` says that if a box chooses otherwise than its witness, "the two records then differ, and the leaf is refused".
- With breakpoints 0.8 ε apart either side of a cut, the two choices gave different cuts on one identical record.
- I see no false certificate from it: the box's class is proved for every member under either choice (inspection). The sentence needs that argument in place of this one.
- Row: `two_choices_of_the_nearer_breakpoint_leave_two_records`.

**m4. MINOR, demonstrated, sure. "By type" is too strong for certified images.** `topo/src/edge_wedge.rs:80`; the closing note of `an-edge-running-past-its-rows-domain-...`.
- `SideImage::of_edge` takes any stored `PcurveCache`. Nothing checks that it was certified for this edge, span or surface.
- I put another strut's cache on a strut of a box loft. `edge_wedge` answered `Crease` with the same margin as before. Only the finish refuses it.
- The protection is check 8 at rest, not the type. Anything that reads a wedge before the finish does not have it.

**m5. MINOR, by inspection plus one run, sure. Several "refused" cases in the body raise nothing at rest.** `topo/src/validate.rs`, `wedge_reading`: `WedgeRung::Span` gives `Unmarked` and no finding.
- An undecided `contact_row_span`, including the pairing cap, comes back at that rung, and so does an undecided cover.
- One random loft had a junction held as `ContactUndecided` and finished.
- That behaviour is older than this PR. The body should say "no class, and no finding at rest" where it says refused. The stray first row at degree 2 and 3 does refuse, at the `Wedge` rung.

**m6. MINOR, by inspection, sure. Stale text.**
- `docs/predicate-dimension-audit.md:470` names `spans_within`, which is gone, and describes the old `contact_row_span` margins. Line 469 credits the row's way to `net_pieces`; it is now `WallRow::of`.
- `row_contact.rs:14` still says "two spline charts' nets along a row they share".

**N1. NOTE, demonstrated.** A shared row's certificate asks the whole-edge reader alone. It reads `Crossing` for the degree-2 wall with a 0.9 ε stray, which the stations read smooth. `run_checks` discards the class and the fold refuses later, so I found no wrong result.

**N2. NOTE, by inspection, likely.** Where two offsets add (the copy's δ and a merged breakpoint's slide), the moved wall is within 2 ε of the stored one, not ε. The slide also needs `b` to fall off before the wall's speed along the edge grows. The body and `cuts_along`'s doc say "less than the band".

**N3. NOTE, by inspection, unsure.** C7 says "every reading of the class reads this angle". A spline face whose image is no iso row keeps its own normal, and `normals_about` squares only analytic ones.

## The claims

1. **Holds**, with N2's correction. A short wall is no problem, since `b` = 1 throughout also works. Different speeds and equal weights along the row were fuzzed. Poles and weights varying along the edge I only read: a vanishing `C′ × D` leaves the piece undecided.
2. **No false class found.** 22,170 definite `f64` classes at the three ε were checked against the angle evaluated directly at dense points: none wrong. The fuzz covers a straight edge, walls with their own knots, degree 1 to 3 along, weights, reversed, transposed, rippled. It does not cover curved edges or weights varying along the edge. The body's list lacks M1's pairs.
3. **Partly fails**: M1.
   - No wrong piece was seen to be counted.
   - A last span under ε can go unread at an end (m3's second choice), within the vertex's band.
   - The cap is reached by 8 knots 5 ε apart on both walls, offset by 2 ε; 7 are read. I know of no user body like that at 1 nm.
4. **Holds as far as tested.** In two runs, 1,439 pairs had one definite class at both `f64` and `Interval`. Every pair whose class differed also had a different record. `Sym<Interval>` was not fuzzed.
5. **Answered: the image check refuses the swapped pair.**
   - On the lofted cylinder: `Pcurve` findings `RowInterval`, `Certify` (`IsoUnsupported`, and `ResidualExceeded` at `MapResidual`) and `LoopDiscontinuity`, besides `LaminaWedge` and `SliverDihedral`.
   - On a box loft's struts the edge checks see nothing wrong, and `Certify` and `LoopDiscontinuity` refuse.
   - Images slid by 1e-3, 5e-9 and 5e-10, and a reversed one, do not certify.
   - Not tried: swapped sides of a closed wall's seam.
6. **Not sound as documented**: m1.
7. **Not always a refusal** at the certificate (N1). In the fold both must agree.
8. **No counterexample.** 146 random lofts (2 to 5 segments, 2 to 4 sections, twisted, unequal sub-arc counts) gave the same junctions and the same finish on base and head, and none refused to build. None of them was held as `Nets` on base, so they do not exercise that case. `a_loft_joint_and_a_cut_inside_a_sub_arc_...`, which a tracker row says builds two such struts, passes. Pinned corners and placed or patterned lofts: not run.
9. **Typed, but not always loud**: m5.
10. **No code reader left.** Prose: m6.
11. **Every mutant of the contact reader that I tried goes red.**
   - In your rows: `settle_open` off, open cuts closed, the own-breakpoint rule, short stretches dropped, pairings dropped, `nearer` off, the wall's own tangent (the body's), `flips` lost, `held` off.
   - The exception is m2's.
   - The tracker's "true lean past the band beside a ripple" is there, but at 1e6 ε. Mine holds the bar: touch at 0.9 ε, undecided at 3 ε, crease at 11 ε, at `f64` and `Interval`.
12. **The trace is a regression check, not evidence for claim 2.** Bodies this kernel builds have copies that agree to rounding, so they hardly exercise the new angle. It also cannot see the whole-edge reader, and a run at `f64` says nothing of a box.

## Style

- **S1, sure, matters most.** `contact.rs:1900` adds `struct WallRow` where `description.rs:422` already has `enum WallRow`, in the same crate and subject.
- **S2, likely.** "The wall that holds the edge" is written twice: `EdgeOnRow::held` at a point and `net_pieces` along the edge. Only prose says they are one rule. I'd look for a test that compares them at a station.
- **S3, likely.** `cuts_along`, `stretches` and `pairings` are about 270 lines of index bookkeeping, with `Option` ends, `own`, `inside` and `before_start`. M1 lives there. Merging curve by curve in a fixed order is what makes the answer depend on order.
- **S4, likely.** `PAIRINGS`' comment gives the count for the usual case and no reason for 64.
- **S5, sure.** Reflow left two long lines: `certify.rs:6838` and `edge_nurbs.rs`'s doc of `feet_transversality`.

Questions exercised: Q1 to Q7. Q8 in `geom-brep` only.

## What ran

- **Measured:** the fuzz and directed probes; ten mutants, nine over the contact, edge-wedge and seam tests; the lofts on both trees; the planted images.
- **Read:** the design clauses, `contact.rs`'s production code, the PR's diff, `covers`, `wedge_reading`. I read `edge_wedge.rs` in part, not whole as you asked.
- **Inferred:** main's behaviour on M1's pairs.
- Two builds overlapped once for about a minute, against your instruction. Nothing failed.
- I found no defect in PR 10099, and did not look for one.

## Ratings

- **Idiom and structure: 3.** The rule is clean and `PcurveCache` in the reader's signature is good; the cut code is hard to check and holds M1.
- **Test quality: 4.** Nine of ten mutants go red for the named reason; the either-way-round row tests one way.
- **Honesty of docs and comments: 3.** The gaps are filed and marked *Not yet*, but m1, m3, m4 and m5 each state more than the code does.
