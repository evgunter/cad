# Review of PR 10501, head 01346653df (merge base acb3f60b5c)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no box that certifies past a member with another answer. All five sites the body calls "not measured" do part at the merge base and agree at head. The fixes are a doc that states a sign backwards, an answer that loses a turn, lost flip words, and three claims in the text that are false as written.

Tests: branch `attempts/review-ladders-<lane>` (off the head). 10 rows pass, 4 are `#[ignore]`d because they are red at head.

## Findings

**MINOR 1. `partner_side`: a bound that comes to lie on the face now reads as a parting, not a flip.** `vtxfac.rs:446` `PartnerSaid::says`. `Side{along:false}` records `[PartnerSide +]`, `Side{along:true}` records `[PartnerSide +, PartnerAlong 0]`: the common sign is equal, and a name comes and goes. That breaks the second duty on `k_stats::Answer`. At the base the first difference is `ChordSide` Positive against Zero, which `vdiff::FirstTurn` calls a turn. At head there is no turn there, so by `drive::difference` such a leaf would be `Parted`, which E6 calls a kernel defect, and not `FlipCrossing`. The same shape holds for `Side` against `Along(Flush)`, `Along(Curved)` and `Along(FaceOnFace)`. No wrong certificate follows. DEMONSTRATED on the records (red row `a_bound_that_comes_to_lie_on_the_face_is_a_turn`, with the base record printed); the drive's verdict is read off its code, not run.

**MINOR 2. The new doc of `PoleSide` has the side backwards.** `props/curved.rs:99` and the audit row say "Positive on its left, Negative on its right". `pole_side`'s own doc says `Some(Positive)` is right of the loop and `Some(Negative)` left, and the winding argument beside it agrees (the image turns by +2π when the pole is not in the region left of the loop). BY INSPECTION.

**MINOR 3. `asked`'s contract about a silent refusal is false as a general rule.** `k_stats.rs:1668-1673` and the body: "a record no answer leaves, so a run that refuses here never reads as one that answered, even where its caller goes on". Where the caller goes on to ask the same question again, a later answer takes the missing place. The search [limit], [no] refuses and the search [no] answers "no", and both record exactly `[CornerMeets Negative]`. The loop I ran has `edge_witness`'s shape. In production `edge_witness` is safe, for other reasons: a kept refusal ends the search refused, a later yes is the same yes, and each piece's `place` is recorded. But part 2 will move about 70 sites on this sentence. `asked` also drops `Refused::escalated`, whose doc says that the caller records a silent refusal or argues why it need not; `Span::asked` records `SpanRead::Unwalked` for exactly this. DEMONSTRATED (red row `a_piece_passed_over_silently_is_told_from_one_that_answered`).

**MINOR 4. The door's `terminal` change reopens slivers for existing callers, also where no split can help.** `k_stats.rs:1555,1596`. One attempt that ends on a sliver, having caught another reading: final at the base; at head not final, both beside a straddle and beside a *poisoned* reading. A poisoned margin may stay so on any smaller box, so such a leaf can bisect to its floor or budget where it was refused at once. Callers whose attempts can catch readings beside their own ending include `side_at_infinity` (its doc calls a pair in band "the answer") and `Span::asked`. The direction is the safe one, but the body speaks of ladders alone. DEMONSTRATED at the door (`a_reading_caught_beside_a_sliver_reopens_it`, base [true,true,true], head [true,false,false]); no real drive measured.

**MINOR 5. A user can read a flip report with its words gone.** `resolve::FlipSubject` words a flip by predicate name. `ApexSectorRead::Within` has words ("how two corners of the two solids overlap where they meet"); its replacement `RayWithin` returns `None`, so the report says "an unnamed decision" (`boolean/mod.rs:773`). `CornerMeets`, `PieceHeld` and the three `Partner*` names also return `None`; I did not check which of the readings behind those had words. The body says only the escalation is renamed; verdicts are renamed too, and flips quote them. DEMONSTRATED for `RayWithin` (red row).

**MINOR 6. The reason against `Held` is overstated.** The body and the row (line 144) say that at 30 of the 58 sites the answer is written beside the climb, where `Held` never sees it. The body's own heading for the 30 is "more than yes or no, OR written beside the climb". Of the 26 or so I read, about half return their answer through the climb: `partner_side`, `group_nappe`, `unanimous_rim_side`, `measured_ends`, `seam_germ_side`, `tangent_lump`, `pieced_arc::contact`, `FaceOnLocus::at`, `rim_wedge::touch`, `shell_side`, `stands::ladder`, `ladder_agreeing`. Really beside: `pole_side`, `sides_turn`, `cycles_wrap`, `link::place`, `pairs_parity`, `arc_arc`, `unheld_walk`, `bounds_overlap`, `probe_vertices`, `proper_crossings`, `insides_at`, `inside_at_every_vertex`. The conclusion stands, since a dozen is enough. The row's sentence should be corrected. BY INSPECTION.

**NOTE 7. `pole_side` is a new answering attempt that holds an escalation.** `pole_against_arc` answers `Clear` past an in-band `PoleCircle` without superseding it, so the record is `[PoleSide 0]` beside the escalation `PoleCircle`. The base also kept that escalation, so this is no regression. But E6 calls it a kernel defect, and the parked row `the-reader-door-keeps-an-answering-attempts-escalation-…` plans to panic on it. Its blockers should name this site. DEMONSTRATED at f64 (red row).

**NOTE 8. A debug assertion can now reach the certificate.** On a curved face `curved_midpoint` runs `Held::check` (F38, `check_unlogged`, only under debug assertions). Inside `piece_held`'s attempt an undecided check is handed to the frame, stands beside the answer and stops the leaf. I expect the window to be tiny, since the carrier must read Zero while the residual does not. BY INSPECTION.

**NOTE 9. The hosted gate says nothing about this head.** The PR is a draft: "gate ok" is green with every test, lint and interval job skipped. The evidence is the author's local run, which I did not repeat, and the runs below.

## Claims

1. **Held** at all six. Random boxes with sampled `f64` members, and no member that recorded as its box did answered otherwise: `rays_within` 23,436 clean boxes, `partner_side` 17,534 over all six readings it returned, `piece_held` 514 (that count is from the base build). Smaller draws at head (300, 300 and 12) assert more: every member that decides answers and records as its box. `point_in_loop` asserts that over 5,922 boxes. `any_corner_meets` and `pole_side`: one box each, and by reading. See MINOR 1 for the kind of difference.
2. **Broken as stated, held in production.** Catch sites read: `agreed_side` (catches only `Escalated`, which always leaves an escalation), `edge_witness`, `insert`'s two `rays_within` calls and the `partner_side` call (all `?`). `overlap_as`'s callers store the refusal.
3. **Partly broken.** f64 answers are untouched: only the unanswered path changed (by reading). It can spend splits where the drive refused at once (MINOR 4).
4. **Held.** Exhaustive: all 9,331 runs of up to 5 items over {yes, no, in band, limit, unsettled, abort}, both ladders, against the old climbs: same outcome, same refusal, same number of items read. Mutant: the four pins are red with `AFM_PLAN` limited to their own functions, and an unplanned control stays green. Deleting the two new markers turns `any-climb-pins` red.
5. **Held.** With a corner on every ray's line: decided grazes leave no escalation, slivers at all 16 a final one, a wide box an open one.
6. **Held** for planar faces, at a convex and a reflex corner. The corners are now read only where no end rests in the face; before they always ran. No answer changes. The curved arm was not run.
7. **Refusals: held** by reading and by the climb equivalence. **Flip reports: broken** (MINOR 5).
8. **False as worded, right in its conclusion** (MINOR 6).

Measured partings, box against member, red at the base and equal at head: `pole_side`, `rays_within`, `partner_side`, `settle_in_face` through their production functions; `any_corner_meets` through its ladder with fed readings, not through bodies. All are at the record level (`Interval` against `f64`), not through a drive.

## Design

`asked` around the whole question is the right shape, and I would move the rest onto it. Three things to settle before part 2:
- **`climb_any` returns a bare `bool`.** At least four of the 23 yes-or-no sites left hand back which item answered, for their refusal's words: `gaps_apart` (index and gap), `blocked` and `held_cut` (the owner), `wedges_overlap` (the index). None decides on it, but they do not fit the signature, and `Value` admits no index.
- **Silent refusals** need one rule at the door (MINOR 3): record one, or hand `escalated` on.
- **Holding claim 1's duty.** A type can hold part of it: a climb that takes a token only `asked` hands out would make "no `Any` climb outside a question" a compile error. That `says` is injective can be one generic test over an enumerable `Answer`. That nothing is written beside the climb no type here holds; a gate on `&amp;mut` captures would be a heuristic.

**The table can be trusted as a plan.** I read about 40 of the 58 climbs, and two of the hand-held runs. No site is in the wrong yes-or-no list in a way that loses a choice. The one false thing is the sentence over the 30. It lives only in the PR body, though the row points to it.

## Departures from the row
- Not `Held` but `asked`: said, with an overstated reason (MINOR 6).
- Counts corrected from 58 to 77: said.
- "Each site through the door" is split in two parts: said and scheduled.
- The change to `terminal`: said; its effect on existing callers is not.

## Ratings
- **Idiom and structure: 4.** One discipline and small call sites; `piece_held` is 45 lines with an `unreachable!`.
- **Test quality: 3.** The door row and the leaf row pin the contract; five of six moved sites had no box row, and `terminal` has none for an existing caller.
- **Honesty of docs and comments: 3.** The body is open about what was not measured; MINOR 2, 3 and 6 are false sentences.

## What I ran
Lib tests of `geom-core`, `profile`, `geom-brep` and `topo`, my own rows only, at base and head; the mutant build of `geom-brep` and `topo`; `any-climb-pins` clean and with markers deleted. Default ε only. Not run: any `editor-core` drive (the author's leaf row included), the full suites, the slow set, demos, other ε. I read no other review branch, transcript or new comment.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8; Q6 only through the departures above. The first three matter most.

- **`k_stats::asked` and `Span::asked`** (`k_stats.rs:1678`, `curve_pair/span.rs:1257`): one name, nearly one job, two answers to a silent refusal. One of a class: `piece_held` and `point_in_loop` each unpack `Unanswered` by hand as well. Sure.
- **Two conventions for yes and no.** `Answer for bool` says yes is Positive, and `PointInLoop` records inside as Negative. `piece_held` maps bool to Sign by hand though `Answer for bool` lands in the same PR. Sure.
- **`Answer`'s three duties are prose alone**, and the PR's one new multi-valued answer breaks one of them (MINOR 1). I would look at every other `impl Answer` for the same. Sure.
- **`pole_side` goes `Sign` to `Option&lt;Sign&gt;` to `Sign` to `Option&lt;Sign&gt;`** (`curved.rs:5745-5751`), with `Sign::from` on a `Sign`. The inner reader could return the `Sign` it has. Sure.
- **`PartnerSaid::says` has an arm for `FacesInOnePlane`** (`vtxfac.rs:462`), which `read_partner_side` never returns; the caller makes it. Probably dead. Likely.
- **`climb_any` and `climb_every` are one body written twice** (`ladder.rs`), differing by two negations. Fine at two. Unsure.
- **`ladder.rs`'s module doc now holds both rules**: the paragraph that a kept run is spliced superseded, and the new one that inside a question it only picks escalations. A reader of the first alone gets the old story. Likely.
- **`overlap.rs:651`, doc of `any_corner_meets`**: a line of over 100 characters left by a re-wrap. Sure.
- **`asked`'s doc is far longer than its body** (`k_stats.rs:1658-1677`), and its longest paragraph is the one that does not hold. Likely.
