# Review of PR 10501 at 01346653df (merge base acb3f60b5c)

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate at any of the six sites, and the five that rested on reading now have a measured parting. No MAJOR, six MINOR. M1 to M3 are fixes for this PR. M4 to M6 should be settled before part 2 copies the shape to about 70 sites.

Tests: branch `attempts/review-ladders-<lane>`, commit <commit>. Four rows there are red at this head on purpose, one each for M1, M2, M4 and M5.

I saw no other review, branch or transcript.

**The gate has not run on this head.** `gate ok` is green, but every test, lint and demo job was skipped (draft PR, runners on "mindful"). The verdict on the existing suites rests on the author's local run, which I did not repeat.

## What the boxes showed
Random poses about the band's edges, each moving with one parameter. Each is read over a box at `Interval` and at 9 members at `f64`. "Answered" means the box answered with no escalation left on the frame. These are site-level runs of the production functions, not whole drives.

| Site | answered | records part, base | records part, head | member answers otherwise |
|---|---|---|---|---|
| `rays_within` | 14156 | 1707 | 0 | 0 |
| `any_corner_meets` | 18219 | 2634 | 0 | 0 |
| `partner_side` | 8849 | 1637 | 0 | 0 |
| `pole_side` | 3117 | 119 | 0 | 0 |
| `piece_held` | 3275 | 471 | 0 | 0, but see M5 |
| `point_in_loop` | 3828 (base 2020) | 0 | 0 | 0 |

- At the base, `point_in_loop` keeps a set-aside ray's escalation, so fewer boxes count as answered.
- At the base, `piece_held` is my shim of the old hand-held run.
- `partner_side`'s `Along(Curved)` never came up among the answered boxes, so it is not covered.

## Findings

**M1, MINOR. `partner_side`: a bound that comes to lie on the face is no longer a turn.** `topo/src/boolean/vtxfac.rs`, `impl Answer for PartnerSaid`.
- `Side{along:false}` says `[PartnerSide +]`. `Side{along:true}` adds `PartnerAlong 0`, and `Along(Flush)` adds `PartnerAlong −`. A name comes and goes, which `Answer`'s second duty (`k_stats.rs`) says reads as a parting.
- DEMONSTRATED: `review_a_partners_bound_coming_onto_the_face_is_a_turn` is red here and green at the merge base.
- Effect, by reading `classify_replay`: such a leaf was a `FlipCrossing`. It is now `Parted`, or, where the leaf refuses with `PartnerAlongFace`, it bisects to its budget. This is a lost diagnosis and not a wrong certificate. Such leaves should be rare, since the face must hold the bound over the whole leaf.
- The curved arm has the same form (`PartnerAlongCurved`), BY INSPECTION.

**M2, MINOR. Two questions have no words where their readings had them.** `topo/src/boolean/mod.rs`, `decision_words`.
- `RayWithin` and `CornerMeets` return `None`. `ApexSectorRead::Within` and the `FateRead` wedge readings say "how two corners of the two solids overlap where they meet".
- DEMONSTRATED: `review_each_question_has_the_words_its_readings_had` is red.
- Effect, by reading `editor-core/src/resolve/mod.rs` `FlipSubject`: a name lost to such a flip now reads "the margin of an unnamed decision". That is at `f64`, in what a user reads, so the body's "What a user reads" is wrong here.
- `PartnerSide` is no regression: `ChordSide` had no words either.

**M3, MINOR. `SphereFaceRead::PoleSide` is documented the wrong way round.** `geom-brep/src/props/curved.rs` (the enum's doc) and the new row in `docs/predicate-dimension-audit.md`.
- Both say "Positive on its left, Negative on its right". The code and `pole_side`'s own doc say Positive is right of the loop.
- DEMONSTRATED: `review_a_pole_left_of_a_loop_records_negative` passes, with the pole in the left cap recording Negative.

**M4, MINOR. `asked` calls every refusal `AttemptEnd::Unread`, so a question can be final where an item did not settle.** `geom-core/src/k_stats.rs` `asked`, and `ladder.rs` `climb_any` / `climb_every`.
- An item refused with standing `Refusal::Unsettled` and no margin, beside a terminal sliver, leaves a terminal escalation. The new rule says final "only where every reading left undecided is".
- `Unread` is documented as a claim about every member, which `asked` makes without the argument it asks for. `climb_any` holds the `standing` that would tell them apart, and drops it.
- DEMONSTRATED at the door: `review_an_item_that_did_not_settle_keeps_the_question_from_being_final` is red.
- By reading, the merge base was final here too, so it is no regression. I did not find a moved site that reaches it.

**M5, MINOR. `piece_held` certifies boxes that hold a member which refuses, more often than before.** `topo/src/boolean/reduce.rs`, `settle_in_face` and `piece_held`.
- DEMONSTRATED: in 61 of 3275 answered boxes the witness's record matches and some member refuses at `f64`. At the merge base it was 16.
- Example: a piece leaving the L's corner (2,1) by (1.2e-8, p), with p in ±5e-8. The box answers "not held" at the corner. At p = −5e-8 the member finds its midpoint clear of its end, goes to the midpoint read, and that is in band.
- Cause: the gate `one_vertex_at(mid, p0).is_ok()` takes any undecided distance as "within the band of its own end". Over a box it can only mean "too wide", so the corner speaks for pieces it was not meant for.
- The step's reason ("whatever the other left undecided") names the other corner. It also supersedes this gate's escalation and does not say so.
- No member gave the opposite answer. I did not show that a whole sweep reaches this pose.

**M6, MINOR. "A run that refuses here never reads as one that answered" is false for more than one question.** `k_stats.rs`, `asked`'s doc, and the body's claim 2.
- DEMONSTRATED: `review_two_questions_do_not_record_which_was_refused` passes, and shows it. [refused, yes] and [yes, refused] leave one record.
- No moved site is exposed. `agreed_side` goes on only from `Escalated`, which leaves an escalation. `edge_witness` goes on from any refusal, but its result is the same in either order. The other callers return.
- It matters for part 2, because the sentence is written as a licence. `Span::asked` (`geom-brep/src/curve_pair/span.rs`) already meets both M4 and M6: it ends `Unsettled` where there is no margin, and records `SpanRead::Unwalked`.

**N1, NOTE. A sliver beside a poisoned margin now splits, where it refused at once.** `read_in_turn_with`. DEMONSTRATED at the door (`review_a_poisoned_margin_beside_a_final_one_is_not_final`); that it was final before is by reading. The ladder ranks a poisoned margin as a limit, so the two disagree. It ends at the depth or leaf budget, never for ever.

**N2, NOTE. "At 30 sites `Held` never sees the answer" overcounts.** `sectors::tangent_lump` and `join::seam_germ_side` are on the list, and both return the climb's own answer. The body's heading ("More than yes or no, **or** written beside the climb") is right. The row's sentence and the body's bold one are not.

**N3, NOTE. Three of the "yes or no" 25 hand out more than a `bool`.** `insert::blocked` (the owner), `shell::walls_cross` (the overlap's length) and `face_crossings` (the window and why). For the first two I saw only refusal text use it. `climb_any` returns a `bool`, so moving them as listed loses it. I did not trace `face_crossings`' window.

## The claims
1. **Held** for what callers go on from, at all six. M1 is about how a difference reads, not whether it shows.
2. **Broken as worded** (M6). Held at every moved site.
3. **Held in part.** At `f64` the change does nothing, since a point margin carries neither flag. Answers are untouched. It cannot split for ever. It can spend budget where it refused at once (N1). I read the callers in `geom-brep`; for `topo`'s I read none closely.
4. **Held.** With the mutant built and planned by hand, all four pins go red: `rays_within`, `any_corner_meets`, `partner_side`, `pole_side`. Aborts by inspection. `any-climb-pins` passes (58 sites).
5. **Held.** At every member of 3828 boxes, all 16 rays that answered read the box's side.
6. **Held** for answers and records, with M5. The contacts written are by inspection only.
7. **Broken** (M2, and M1's class of refusal). The refusal errors themselves are unchanged, by inspection.
8. **Partly true** (N2). The decision it supports is still right.

## The design
- `asked` around the whole question, with `climb_any` / `climb_every` over it, is the right shape for the rest, once M4 and M6 are settled. `asked` and `Span::asked` should be one door first.
- **A type can hold part of claim 1.**
  - `asked` takes `FnOnce`, so readings may write to a captured `&amp;mut`. Taking `Fn` would refuse that at compile time (a `Cell` still passes).
  - A token handed to the closure and required by `Answering::Any` would make a climb outside a question fail to compile, which is the end the row asks for.
- Neither checks that `says` tells answers apart. The box-against-members harness on my branch does, and is cheap: all sites run in under 4 s once built. I would ask for one per moved site.
- **The table can be trusted as a list, less as a sort.** `read_identity` (11) and `argmin_decided` (8) recount exactly. Of about ten ladder sites I opened, five are described wrongly (N2, N3). I did not check the 81 held runs.

## Departures from the row
- Not building it in `Held`: stated and argued, with N2's overcount.
- Two parts, with the counts corrected: stated.
- Not stated: the turn lost in M1, and the lost words in M2.

## Ratings
- **Idiom and structure: 4.** One discipline reused, `Held` untouched, small sites. Held back by a second `asked`.
- **Test quality: 3.** The door's row and the plate's row pin real contracts, but five of six sites had no box, and the final-only-if rule is tested only on margins.
- **Honesty of docs and comments: 3.** The body is candid about what is not measured. Against that, M3 is reversed, M6 overclaims, and "what a user reads" is wrong.

## What I ran
- The six fuzzers at head and base; the door probes and the turn, words and pole-side rows at head; the turn row at base too.
- The mutant on four pins, `any-climb-pins` and `reader-door-catches`.
- All at the default ε (`pole_side` at a fixed band of 1e-9 to 1e-8). No full suite, no other ε, no demo, no drive.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files named. The ones that matter most are marked **(!)**.

- **(!) Q1, sure.** `k_stats.rs` `asked` and `curve_pair/span.rs:1257` `Span::asked` share a name and nearly a job, and differ exactly where M4 and M6 bite. With `ask`, `asked`, `asked_bare`, `read_in_turn`, `_with` and `_after`, the door now has six spellings. I would look for more local wrappers of `ask`.
- **(!) Q2, sure.** `asked`'s contract ("`says` tells apart any two outcomes the caller goes on from") and `climb_any`'s ("it may name a refusal and decide nothing") are held by prose alone. About 70 sites will be moved under them.
- **Q1, sure.** The PR adds `impl Answer for bool`, yet `piece_held` maps a `bool` to a `Sign` and back by hand, as does `point_in_loop`, because `read_in_turn` takes a `Sign`. They also differ: yes is Positive everywhere but `PointInLoop`, where inside is Negative.
- **Q4, sure.** `profile/src/validate.rs`'s module doc says every decision has one of the names in its table (rows at 141 and 142 for the rays). `PointInLoop` is not in it.
- **Q5, likely.** `AttemptEnd::Unread`'s doc demands an argument from whoever claims it. `ask(name, readings, |_| Unread)` claims it for every reader with none.
- **Q3, likely.** `a_box_that_sets_a_ray_aside_certifies_whole` checks that a box certifies, and nothing checks that one which must not certify does not. A `says` that merged two answers would leave the suite green at five sites.
- **Q6, likely.** "Not measured" at five sites is disclosed in the body and scheduled nowhere: neither the row nor part 2's end asks for it.
- **Q7, likely.** `PartnerSaid.side` is an `Option&lt;SideCode&gt;` whose `None` and `On` both say Zero, and `On` cannot occur (the `find` excludes it).
- **Q7, unsure.** `read_in_turn_with` folds into a tuple read as `held.0` and `held.1`, beside `terminal` and `in_band`, which are the same two facts named. `held` is also the ladder's word for something else.
- **Q7, unsure.** `climb_from` takes `caller` in every build and silences `unused_variables` outside the mutant.
- **Q7, sure, small.** `pole_side`'s `.map_or(Sign::Zero, Sign::from)` converts a `Sign` to a `Sign`.
- **Q2, sure, small.** `any_corner_meets`' doc has one line past 100 columns, left from the edit.
- **Q1, unsure.** Five new audit rows repeat "no margin, the readings' own rows are the attempt's". With 70 more to come, that table grows by one sentence copied per site.
