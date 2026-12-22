(ONEROUND orchestrator) **Fix list for PR 9767 (`oneround/face-pair-door`), from both reviews of `b72f9938aa`.** The door itself held: no valid body gave a `Two` without a point of a face past the band, and the inside point was in its face on every valid face tried (over 130). What is below is one pass. Push once, green.

Rows you can lift are in `briefs/face-pair-fix-rows.md` on this branch.

## Order

1. Merge the base: `oneround/ev-definite-sign` @ `b0a400f7a6` (it holds today's main). Check `git merge-base --all` first, since a shallow clone finds a false second base.
2. Settle wall 3 (A5), because its answer may change the rest.
3. The code (A1 to A4, B), then the rows (C), then the words (D).
4. Before the push: the workspace at the default ε, at 1e-12 and at 1e-6; the tour walk at 1e-12; `scripts/run-gates.sh`, the rustdoc gate, clippy as CI runs it, `ruff check`, the slow rows that reach the door.

## A. What must change

**A1. An inside point and the face's cover must agree.** `cyl_wall_sheet` leaves its wall with a sense that disagrees with its loop. The placement door then reads the face as its complement and mints `(1, 0, 1)` on a wall whose z runs over ±0.5, `with_inside` hulls the cover out to it, and the door answers `Two` at k = 10 to 19 where the truth is 5ε to 9.5ε. Tier 1 passes such a face, and only the at-rest gate refuses it.
- The rule: a point decided in a face lies in that face's cover already. Where the gap to the cover is decided past the band, two of our own readings of one face disagree, and the pair is refused with a typed cause that names the face and the disagreement. No panic, since a body in mid-operation can hold it, and no silent drop.
- ~~A gap in band refuses the same way.~~ **Changed 2026-12-22:** only a gap decided past the band refuses; every other gap hulls. It refused bodies the at-rest gate passes (a face whose boundary stands in band off its carrier, up to 5.5ε), and the hull holds the cover and the point both, so the claims over it are sound whichever way the gap falls and nothing is concluded from it. A gap that is not a number still refuses.
- Say in the doc what this does not catch: a complement point that happens to lie inside the cover. A face whose sense and loop disagree has no region of its own, and the at-rest gate is what refuses it.
- Count how often the new refusal is reached over the four suites. I expect none but the mis-sided fixture; anything else comes to me.
- `face_inside`'s `Err(_) => Arc::clone(reach)` in `read` goes with it: a point that is not a number is refused, not dropped.

**A2. No token travels between faces.** Hulling the decided face's inside points into every face of the seat turns no row red. Make one function of `face_reach.rs` take a face and give back that face's region with its inside points known on it, so that `InsidePoint` never leaves it. If the type is then private to the seam, say so in the fence. If something stops that, tell me before building another shape.

**A3. The record on `InsidePoint` is empty.** The margin was `None` on all 133 faces, `CurvedBoundary` is never minted, and `how()` and `margin()` have no reader. PR 9596's approved text says the token records how the point was placed.
- Keep the record and make it true: call `face_placement` under your decision name instead of restating it (`inside_point` is a second spelling of that function), keep the margin of the plane's on-plane decision, and let the placement say which pass placed the point instead of inferring it from the margin.
- Delete what then has no reader and no use in a refusal or the log, and tell me which part of the record you could not fill honestly.

**A4. `read` can panic on a knife edge.** "A face decided past the band at every point has a point known past it" compares a bound over a cover with readings at points. They are two computations, and at the band's edge they can fall on either side. Refuse in band there, quoting the point's own reading. A row: two parallel faces a gap of K·ε apart, stepped a few ulps to both sides, at each ε and both scalars: an answer or a refusal, never a panic.
- `Disjoint` stays a panic. Its message and the `# Panics` section blame the bounds alone; a face that stands off its own carrier reaches it too. Name both.

**A5. The tour's wall 3 at 1e-12.** Red on your head (`SplineCrossingUnsettled` where the pin says `GermFrameUnsupported`). The base's hosted run was green, but a hosted run tests the merge with main as it stood then, so it does not settle whose move this is. Your local walk on the throwaway branch does. If the base moves it alone, one line in the body. If your door moves it, name the pair and the door's two answers, and class it.

**A6. The reds of this PR's own making.**
- `claim::rows::radii_that_differ_read_as_the_datum_widened_by_the_tilt` at 1e-12: compare against the radii as stored. Check every sibling row that pairs a `1 + k·ε` radius with a relative `1e-6`.
- The five ruff errors in `door_tally.py` and `mutants.py`.
- The rustdoc link at `carrier_pair.rs:188`.
- `wedge_flush_on_a_block_top::a_wedge_tilted_in_band_…_bounds_margin` costs 0.258 s against 0.25: find what the inside search spends there. If it is one search per in-band pair repeated for the same face, hold the result per face for the read. Otherwise it goes to the slow set.

**A7. The known-point fence lost ground.** It now passes three calls the base caught: a turbofish (`Reach::<T>::of_face_region(`), an alias (`use … Reach as R`), and a free function after an impl block, which it credits to the impl. Each gets a selftest case that fails on today's script. Where the owner cannot be read, the fence reports the call.

**A8. The census asks about the area two faces share (added 2026-12-22).** The merge of PR 9731's rows showed two opposed pairs losing their finding: the door decides `Two` from a corner of one face that lies outside the area the two share, and `door_one` skipped the pair.
- The rule: the shared area is part of each face, so `Two` answers for it only where each face has a known point decided off the other's plane. Where one face has none, the pair is read by `undecided_carriers`.
- Not every `Two` goes to the sink reading: that reports a wedge resting on a floor by its edge as thin.
- Not reached by the rule: crossed planks in band over the crossing and past the band at both far ends. The lane prints what the whole census says there, on main and on the branch.
- Measured only: whether a recorded rest on a plate much wider than what stands on it newly refuses (`contact_verify`, `one_carrier`).

## B. Readers

**B1. The census.** You list `census.rs` as unchanged. Its input changed: a pair tilted in band used to arrive as `Escalated` and now arrives as `Undecided { relation }`. So `one_carrier`, `in_band_reading` and the face-pair patch confirm (`confirm_patch` in place of `CensusEscalated`) take other arms, and the findings on one bracket body differ between base and head.
- Read each of the three for what it now does with a tilted in-band pair and with an unread one, and say whether that is right. An unread pair is not "a patch, which the patch door reads" on its face: show what that door says of one.
- One row per arm, with the finding it must give. Put them in the body's reader list, classed as moved.

**B2. Small ones in the door's refusals.**
- Where `orientation()` refuses, it replaces the in-band or unread cause. Keep both, or say which wins and why.
- `known_inside` is true when any face of either seat has a point. The refusal should say unread where the face it quotes has none.
- `merge_faces.rs`' text says the face is too thin or degenerate. Unread has other causes; state what was found (no point could be placed inside the face), then the common reason as one possibility.
- `rest_pair_verdict` reports an unsigned `Two` as `Positive`. Say it has no side.

## C. Rows

- **C1. The row's cylinders, sided, as a held row** with cubes beside it, at each ε: One, in band and Two at the k where each now falls (cylinders by our reading: in band over k = 2 to 19, Two from 20). `fpd_probe.rs` gives its sheets sides, or goes.
- **C2. An inside point is in its face by a reader that is not the placement door.** The given rows cover an L, a U, a comb, a holed top, the lunes and walls across the seam (side those walls first). `a_lune_knows_points…` and `a_sphere_cap_knows…` check only the carrier; give them the same.
- **C3. Mutants that survive everything, each to be red:** the sphere arm of the tilt without the centres' separation; the cone arm without the half-angles' difference; `range_over` reading its far distance from the site alone. If the last is equivalent, prove it in the code and drop the second point. In geom-brep's own rows, the width dropped (a given torus row does it).
- **C4.** The rod turned 1e-8 about x accepts an answer or a refusal, so it did not see this PR's move. Pin what it now gives. Look for others of that shape among the rows whose door answer moved in your tallies, and pin those.
- **C5.** The five inside-point mutants of the body go in `mutants.py`. `tilt_definite_sign_as_two` plants `TwoKinds`: rename it or plant `Two`.

## D. Words

- **The body, class C, cylinders:** the paragraph on "the point inside brings Two back" is false; it described the mis-sided fixture. Sided cylinders newly refuse over k = 9 to 19 (base Two, now in band), and k = 1 and 1.5 become One. The refusal is right: no point of either face stands past the band.
- **Class B** is faces a few band-widths *wide*, of any length: strips 11ε and 13ε wide folded at 20° to 160° went from two carriers to unread.
- A ridge no higher than 3ε on a long face changed class; name it.
- Class E "renamed, not moved" holds for the refusal a user sees and not for the census (B1).
- **"The ladder" in files you touch**, where the ladder no longer decides (`carrier_pair.rs`, `merge_faces.rs`, `holdings.rs`, the census arms of B1). Not the whole crate.
- `with_inside`'s doc presents growing the cover as routine; A1 changes it.
- `CoincidenceMeasure::Unreadable` and `::Unread` sit side by side with different meanings. Rename the older one if it has under about twenty uses; otherwise say in each doc how it differs from the other.
- `read` is about 250 lines. A2 lifts out the inside pass; split the claims pass from it too, if that needs no new type.

## Not in this pass

The orientation levered at the first face's ball, `one_record::region_bound` and the editor replay's `carrier_pair_arm`: file one item for the three if none covers them. `cylinder_pair_data`'s doc: fix the sentence only. Two adjacent faces given one record that read `Two` on a corrupt body: leave it.

## Report

The head, the hosted run, each item above by its number (done, or what you did instead and why), the mutants' table, the count of A1's refusal, and the body rewritten in place. No model or tool name anywhere. Then both reviewers read the delta.
