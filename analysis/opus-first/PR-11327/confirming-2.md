# Second confirming read of PR 11327 at fc0339d0c63 (base 24887c27507, built and run beside it)

## Verdict: NOT-MERGEABLE-AS-IS

M1 to M4 of the first read are cured, and the lane's own tally holds. But the head still refuses ordinary scenes that main builds: a piece that touches the wall or floor where a filled inner edge ends. It is one naming statement, and I confirmed the cause. A second MAJOR is a finding that main's blend states and this one drops in silence.

I closed the read early on your message. What I did not reach is at the end.

## Findings

**MAJOR 1 (regression). A piece that touches only the face a filled edge ends against refuses the blend, `ContactCarry { Stale }`.** DEMONSTRATED, sure.
- **Code:** `crates/sweep/src/blend/open/end_face.rs`, the cut-off carve: `Convexity::Concave => rec.grown.push(end.face)`.
- **Cause:**
  - The comment above that line says a concave edge's end always *gives* the end face something. That is true at the L's open top.
  - Where the edge ends at a wall or floor, the fill *covers* part of that face, and the module's own header says so.
  - The covered part is then named neither removed nor a strip, while the face counts as divided. So a touch wholly on it is stale.
- **Proof of cause:** with that push switched off, all 16 runs of the scene file below build, 14 of them exactly as the direct side. The push can't just go: `a_false_record_on_a_cap_refuses_stale` then goes red.
- **Scenes.** Main builds each of these by both verbs, and the head refuses each:

| Host | Edge filled at 0.3 | Other piece |
|---|---|---|
| tray corner, `[0,3]³` less `[1,3]³` | (1,1,1)–(3,1,1) | block x 1..1.5, y and z 1.02..1.06, on the end wall (same at Interval) |
| the same tray | upright (1,1,1)–(1,1,3) | block 1.02..1.06 square, or a rod of radius 0.02, standing on the floor |
| an L united with a plate | its crease | the same block standing on the plate |
| a pocket | a bottom edge | a peg on the end wall, touching by a face, an edge or a point |

- That is 14 of 16 runs. Two more chamfers do it: a block at 1.05..1.1 in the tray, and one in a channel.
- Where the block also rests on the filled walls (y 1..1.05, z 1..1.1), both main and head refuse. The direct side builds and says one overlap.
- No row has a fill that ends at a wall. Scenes: `end-wall.txt` on my branch.

**MAJOR 2 (regression). The blend says nothing of touches that main's blend says or records, where the operand's `⊔` could not record them.** DEMONSTRATED on the head and on main, sure of the facts. I did not isolate the cause.
- **Two plates side by side, each with a post, one foot filled** (chamfer): main says 7 pairs unread, as the direct side does. The head says 0, with no record.
  - Blending both feet, main says 10 and the head 0. The fillet of both feet is silent on the head too.
  - The plates rest on each other along a whole face.
- **The L and the triangle (1.3,1) (1,1.05) (1,1.3), z 0.2..0.6, with only the triangle's edge at (1.3,1) chamfered:** main records 6 true touches. The head has no record and no finding.
- The new P2 row `a-blend-says-nothing-of-a-touch-that-its-assembly-could-not-record` covers the behaviour, but misses two things:
  - It does not say that main does better.
  - It gives the cause as "every corner on the other's boundary". A curved face near the other piece is enough.
- The assembly before the blend does say these touches, so the document as a whole is not silent. If you weigh that as enough, this is a MINOR on the row and the body.

**MINOR 1. The argument in `blend/reach/grown.rs` about two bands of two solids is false.** DEMONSTRATED, sure.
- It says that where two fills meet, one meets a wall of the other, because no point outside a ball is extreme.
- A band's side is a tube and not a ball. Where it bends round a post it is a saddle, and two saddles can meet at an extreme point.
- **Counterexample:** two balls, each with a thin post, with equal fillets at the feet. A place is outside both solids and inside both fillets. By a numeric search, no wall of either is in the other's fill, with about 0.015 to 0.05 fillet radii to spare.
- **I found no silence from it.** The closed form says Overlap or Undecided, and the grown band says Undecided. So the sentence has to go, or the bands have to be read.

**MINOR 2. The docs do not list the case of a fill on the other piece.** DEMONSTRATED, sure.
- Two L's stacked, both creases chamfered in one request: the blend says one pair undecided, and the direct side says nothing. Main says the same.
- The sweep README's *Not yet*, the P3 row and the body all speak only of a *cut*.

**MINOR 3. Two conditions have no red row** among those I ran (see claim 7). DEMONSTRATED.

**NOTE 1.** A block half under a round foot's fill can lose the record of its rest. Example: post of radius 0.5 filled at 0.3, block x 0.5..0.8, y −0.5..0.3, or x 0.5..0.9, y −0.5..0.1. The direct side records the rest on the plate. The blend says the overlap and 9 or 11 pairs unread, so it is loud. The README says such a touch "keeps its record on what is left". Main says no overlap for the first of these, by a chamfer.

**NOTE 2.** The closed row `a-blends-shrunk-cap-and-end-faces-are-unnamed-so-a-touch-there-refuses-stale` is not done: MAJOR 1 is that refusal.

## Claims

1. **Held** for M1 to M4, in the reader's scenes. I did not re-check every other row of `fixes.md`. m2 stays, as decided.
2. **Falsified** by MAJOR 1. In the reader's files I ran on both sides, the head refuses nothing that main builds.
   - **The 23 scenes without a verdict on main:** all are in `r-seq.txt` (two requests in sequence). Main refuses the *first* request, so the runner panics with "holds no body" when it picks edges for the second. They are main's refusals, and hide no build. The other 46 panics there happen on both sides.
   - **My 122 plain scenes, both verbs, most at Interval too:** main refuses 76 of 244 runs. The head refuses 2, one scene of mine that the direct side refuses too. Interval agrees with f64 in every one.
   - **My 200 random scenes, both verbs, head only:** one scene is refused that the direct side builds. It led me to MAJOR 1.
3. **Falsified for silence** by MAJOR 2.
   - Its named suspect, the carry letting go of an unread new cell, lost nothing in any scene.
   - I found no false overlap. The runner flags chamfers with a rod tangent at the trimline. I worked the r 0.1 one by hand, and the rod does dip into the chamfer.
   - Ten of the two-request scenes show one overlap fewer than the direct side. The first read explained these as said at the first request. I did not check each.
4. **Held.** Handing back a cell the operation did not cut turns `a_removed_member_settles_what_a_kept_piece_leaves_unread` red. Otherwise by inspection.
5. **First half held:** two faults there each turn a row red. **The argument is wrong** (MINOR 1).
6. **Held.** It is loud, a finding of the blend's own. It is written in the sweep README and the P3 row, less MINOR 2. `pk.txt` gives 26 of 90, as the body says, and it made nothing refuse. The 19 refusals there are on both sides.
7. **Mostly held.** I planted ten faults:

| Fault | Result |
|---|---|
| `covered_strips` ignores the cuts | red |
| gate reading allowed within one solid | red |
| an unchanged cell handed back | red |
| `refused` ignored in `made_touches` | red |
| `beside` search off | red (2 rows) |
| two made corners recorded | red (2 rows) |
| grown band does not read other solids | red |
| grown fill held whole not said | red |
| `made_unread` never appended when nothing landed (`contact_records.rs`) | **green** |
| `added_material`: a place between edges not asked to be in the other solid | **green** |

   I ran the rows nearest each fault, and not the whole suites. The last one could give a false certain overlap for a piece with a reflex corner. That is by inspection, unsure.
8. **Falsified in places.**
   - Body: "None that the direct side builds refuses here", and "every carve now names what it cuts off a cap and what it gives one".
   - Sweep README: "as the end of a fill does to the cap it ends in".
   - The comment in `end_face.rs`, and the argument in `grown.rs`.
   - I saw no new decision beyond the reading of `[topology.records]` that the body names.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7.

- **(matters most) Q4/Q2, sure.** `open/end_face.rs`: the module header says that on the concave side "the band's fill covers" the sliver. The new comment at the carve says it "gives the face what lies between its two rims". The two contradict each other in one file, and each is true of one kind of end. Convexity of the blended edge alone does not decide it. I would look at every other `match` on `convexity` that stands for "adds or takes" on a *third* face.
- **(matters) Q3, sure.** Every row of a fill's end uses the L's open top. After two reads the scenes are still picked near earlier findings. A fill ends in two ways, and one was never tried.
- **(matters) Q2, sure.** `reach/grown.rs`: a geometric proof in a module comment is the whole reason for not reading a pair of bands. Nothing tests it.
- **Q7, likely.** `landings` in `contact_records.rs`: `confirms.unread.is_some()` doubles as "this caller's gate reads what it made". That is a policy inferred from an output slot.
- **Q7, likely.** `landings` now has `unread` (a flag), `unread` (a refusal), `confirms.unread`, `kept_unread`, `made_unread` and `unread_pair` in one function. It is hard to follow which is which.
- **Q1, likely.** `made_touches.rs` now runs the confirm once more for each record (`refused`), on top of its own reading and the gate's. The comment says why there are two, and there are now three.
- **Q7, unsure.** `BESIDE_A_CORNER` and the search along edges in `added_material` look for a point by sampling. The function has grown four nested closures and may want its own module.
- **Q3, likely.** The fault on `made_unread` suggests that branch changes only which refusal is named. If so, the comment claims more for it than it does.
- **Q4, sure.** "(D1)" still stands at `crates/sweep/src/blend/build.rs:131`, beside the ones that this pass renamed.
- **Q5, likely.** `strips.rs`, `Strip::filled`: the field's doc has to send the reader to `covered_strips` to learn what it does not mean.

## Branch, and what I did not reach

**Branch:** `bypiece/review-11327-7ba647`, commit 4656088e5e136b83b5848835deec9003aab4a6d6.
- `crates/editor-core/tests/review_c/`: the runner. New scenes are `plain.txt`, `rand.txt`, `end-wall.txt` and `d-ends.txt`, and the faults are in `faults-d.patch`.
- `crates/sweep/tests/review_d/two_fills.rs`: the counterexample.
- `crates/topo/tests/review_d/`: the carry's rows alone.
- These are probes that print, not rows for the suite. Clippy and the gates were not run on them.

**Not reached:**
- The full `sweep`, `topo` and `editor-core` suites.
- Main on my random scenes, on `eps.txt`, and its full `ow.txt`.
- A chamfer along a grown run (it refuses by design), and grown bands beyond the PR's rows and my two-fill scene.
- The merge of PR 11330, beyond reading its diffstat. I read the merge of PR 10424 in `blend/`, and not its topo or ledger parts.
- The cause of MAJOR 2.
- Whether the convex case at a wall is named rightly. Three scenes there gave no wrong result.

**Cleanup:** my target directory and main worktree are deleted. A typo of mine left an empty file `/x` on the machine's root. The removal was denied by the permission check, so I left it. Someone should delete it by hand.

