# Review brief: PR 10173, a length short of its bound holds, however near

- **The PR:** 10173, branch `scalar/a-value-on-the-allowed-side-of-its-bound`, FROZEN HEAD `0ecd49c3269cb017f63f3399b1af9352ec75447c`. The PR body is the author's account of an earlier head (`b7cd941c775`), and what it says ran is a claim.
- **The base** is main with PR 10161 (CLEAR, open) merged in, since this PR stands on that one. Make it: `git fetch origin pull/10161/head`, check out `31fe485dd575652eac90680d86c9179e12ffa134` (main), and `git merge --no-edit f322eab832241907e922475cd924254bc403092d` (PR 10161; it merges cleanly). Read `git diff <that merge> 0ecd49c3269cb017f63f3399b1af9352ec75447c`: 24 files. What 10161 itself does is not under review, except where the two together are wrong.
- **What 10161 did and this PR replaces:** `topo::clearance` had its own one-sided reading, `decide_one_sided`, with a `Bar` for the lower bounds on a separation. The author merged it at `4353c9a94f2` and routed both through `k_stats::decide_bound`.
- **Unit row:** `work/scalar/a-value-on-the-allowed-side-of-its-bound-gets-no-verdict.md` (on the branch).
- **Implementer brief**, on `scalar/briefs`: `a-value-on-the-allowed-side-of-its-bound.md`.
- **Tier:** SINGLE, letter M, FULL. A wrong "holds" here tells an author that a part clears when it does not.
- **Ratified text:** `docs/DESIGN.md` `[verdicts.bound]` (Ev, 2026-12-23) and `[verdicts.consumers]`; `docs/ERROR-DESIGN.md` E6.
- **Your rows** go on `scalar/review-allowed-side`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **The door answers as the clause says, at every scalar.** `k_stats::decide_bound` and `decide_bound_flagged` answer `Kept::Holds` where no member is more than ε past, `Kept::Fails` where every member is K·ε or more past, and are undecided between, with the ends on the side the clause puts them. Try `f64`, `Probe`, `Interval` (points, boxes, one-sided infinities, poison), a dual over each, and `Sym`. `past_zero` is a `min`: what does it do to a dual's derivative, and does anything read it?
2. **No definite answer of the old door flips**, and what the new one leaves undecided carries the old refusal whole: its margin, its word on subdivision, its recourse.
3. **What the door logs matters to no certificate.** It logs the sign that was decided, so Holds is on the log as Positive or as Zero. The certified lane compares verdicts exactly with the witness's (E6), and leaves an `Assertion` node's rows out (`drive::certifying_vector`). Is there any other node, or any other comparison of logs, that a one-sided decision reaches: a measure node, a check at rest, the drive's cue in `eval/wire.rs`, the difference between two versions of a document (`resolve::vdiff`)?
4. **`=` is unmoved**, and is exactly both one-sided claims at once.
5. **`Ask::read_at`'s table is right in every cell**, for `≥`, `≤`, the strict question, and a range (`Within` both ends). Swap one cell at a time: does a row go red for each?
6. **A lower bound on a gap proves only `Clear`.** Support, depth and radial gap go through the same table now, against a non-strict question. For `≥ c` a lower bound that is up to ε short of `c` clears the pair: is that right for the separation itself, at each of the three, with their pads? For `≤ c` a lower bound definitely past `c` clears it: the same question.
7. **The strict question is what it was.** Self-intersection keeps the band on both sides: at the sweep, on its lower bounds, and in the verifier. Compare the decisions of base and head on bodies that ask it (at-rest gates, an embedding walk): the log should be the same entry for entry.
8. **`least_distance` and `min_separation` are unmoved.**
   And beyond the pins: `eval/wire.rs`'s cue, which tells a drive to split a box, reads the same door now. Does a drive still split where a split helps, and stop where it does not?
9. **The budget.** A `≥` at or just inside the true gap burned its pairs before. It should now hold at little cost. Time a few poses, base against head, over a box as well as at a point, and look for one that got slower.
10. **`≤` over a box.** `BoxDependent` is still raised where the enclosure reaches from the bound to more than ε past it. Is its new text true of every enclosure that raises it? Can one be raised where every member holds?
11. **What an author reads.** The text of an undecided claim now says that the value is *past* its bound. Is that true wherever it is said, `=` included, and for an enclosure that also reaches the allowed side?
12. **Other places that hold a value against a limit an author stated.** The unit names two. Search for a third (a radius against a stated least, an angle, a tool's own claim) that still reads both sides of the band.
13. **The moved pins**, some of them moved by PR 10161 and some here (`m10_5_clearance_interval`, `m10_5_r1_probes_interval`, `m10_5_r2_probes_interval`, `m10_2_r1_probes`, `clearance_refusals_say_what_they_found`) hold what they held: each asked a bound on or just inside the value and expected no verdict, and now asks one that is passed by a length in the band. Is each old pose, with its new answer, held by some row? I asked for that; look whether it was done.
14. **Docs say what the code does**, `docs/predicate-dimension-audit.md` and the crates' READMEs included, and the clause's *Not yet* is gone and nothing else of the clause changed.

15. **The swap for 10161's helper changed no answer.** The author compared the two readings over 628 enclosures, to an ulp of each edge, and says that they agree. Is that so at every bound a caller can state, for the sweep's sign table and for the three lower bounds, and is what each puts on the log the same: one record for one question? 10161 says of itself that one outcome is recorded, that of the whole margin or that of its part past the bound.

## Out of scope

A claim on a volume (its own unit, being built), and the thickness of a body. Report a defect there as a NOTE.

## Running things

- Where a red looks as if it has nothing to do with a bound, run it on the base before you call it the PR's. Red on main today: `the_public_surface_door_is_read_only_outside_the_crate`, `every_decided_name_is_read` (on `far_edge`), and `random_near_passes_answer_windows_…` at some seeds.
- `sweep`'s slow `self_intersection_proves_injectivity` rows are mine to run, on a merge with main. Leave them out, apart from any that a claim of yours needs.
- Do not wait for hosted jobs.
- Leave out the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests (28 to 53 minutes each) and `every_poked_crowns_crossing_faces_are_never_read_embedded` (over an hour). The parity rows (`the_lanes_record_alike_at_the_nominal_interval`) need `RUST_MIN_STACK=8388608`; leave `cut_cylinder`, `die_composed_tour` and `loft_prism` out.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
