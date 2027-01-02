# READREACH: the log

## 2026-12-20 05:27 UTC: READREACH opens

Opened by splitting BOXFINISH per `work/README.md` Track size: BOXFINISH measured 91 load points against a budget of 30 after the reader door (PR 8457) and the read door (PR 8459) landed. Every row here moved from `work/boxfinish/` by `git mv`, with its id and body unchanged and a dated note at the end of its body; the split is in BOXFINISH's log (2026-12-20). The slate is `work/readreach/plan.md`. Territory is shared with BOXFINISH: run `scripts/work.py territory` on your branch and announce the seam in the PR.

## 2026-12-20: the place node kind (BOXFINISH, `boxfinish/place-node`)

A seam in READREACH's files and SYM's. A place (DL5.2) gets a node kind of its own, `SymOp::Place`, entered through a new declared `Real::from_place`, beside `from_computed` (`real.rs`). At the read door it reads as its point: `sym/read.rs`'s first-order walk takes it like a literal, and the normal-form method encloses it through the session's place numbers, which `sym/signed.rs`'s `enclose_form` reads for the door alone. The identity test (normal form, decision read) keeps it as an indeterminate of its own, as for an opaque node. `sym/point.rs`'s shared walk reads it at its point for the point reading, and gives it no value for `sym/revalue.rs`, which re-values at other inputs. An opaque node now means only a value found by iteration, as E12's sentence already draws the line. The designers' record is `analysis/design-fork/junction-margin-not-a-number`. (boxfinish/place-node lane)

## 2026-12-20: the place node kind after its review (BOXFINISH, `boxfinish/place-node`)

A correction to the line above: "an opaque node now means only a value found by iteration" holds for the eight place steps only, and after the review four of them enter opaque again (`geom::places::at_place`, `Schedule::station`, `spline_trim::refined`, `spline_wall::at_place`: they are handed feet and iterates). About 30 owed `from_computed` sites elsewhere still enter places opaque (SCALAR's rows). The door's normal form now reads a place's number as noted from its node where the form takes it, under an indeterminate keyed by the place's name and number together, so it cannot read another node's number. (boxfinish/place-node lane)
## 2026-12-20: a seam in `sym/read.rs` from BOXFINISH

BOXFINISH's `boxfinish/form-remainder-bound` changes `sym::read`'s `make`: a first-order form's remainder never exceeds `rad(v) + Σ|kᵢ|`, re-centring on `mid(v)` where it would (the form learns from its range as the range learns from the form), stated as `Affine`'s invariant. It closes BOXFINISH's wall-aim row; it files three rows here: the box-resolved normal form, the early forms across a moved bracket, and the wall's turn past `± 0.3`.

## 2026-12-23: one view of a moving value's ends (`readreach/one-view-of-ends`)

Every bracket and validity read of a `Sym` value that moves answers the read door's enclosure (`Sym::door_ends`), but for a value whose expression holds an opaque node, which keeps its own interval (`an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate`); `door_bracket` and `DOOR` are deleted. Six rows close: the bracket row, the two-reads row, the merged validity row, the reported range, the chart windows and the invalid-and-straddling question. The arm row keeps a selection's arm alone. The two rows parked on the bracket row are open, each starting with its recount. A lift's bracket is the interim named on the tier-3 row. (one-view-of-ends lane)

## 2026-12-23: a sitting opens (READREACH orchestrator)

- **The bracket unit is one change at `Sym`, not site work (decided).** The bracket row left open whether each of the 60-odd sites reads the door or the door is every bracket read. The three designers of the wide-support fork settled it in round 10 (one view of a moving value's ends; no cheaper second view), and Ev approved the text on PR 8421. So the ends, the certified bracket, the validity and `bracket_read` of a moving `Sym` are the door's, and no site is edited to ask it.
- **It stacks on CERTREAD's PR 9946**, which makes `Bounds` one read, `ends()`, answering the refusal. Without it there are three spellings to route. Alternative: wait for the merge; the design is approved and the PR is in its gate, so stacking costs nothing.
- **Validity rides the same unit.** A refusal is what `ends()` answers when a value does not certify, so its validity cannot be read through the door in a second unit without a time when the two disagree.
- **Not a selection's arm, yet.** `a-selections-value-…` asks whether the arm is read where the selection is made or where its value is read. The door's walk does the second today. What is left once every read of ends is the door's is measured first.
- **Plain spellings and early forms go now**, beside it: neither depends on it.
- **Tiers, at spec time.** One view of ends: H, dual, because every certified lane over a box reads what it answers, and a wrong enclosure there is a silent wrong certificate. Plain spellings: M, single, FULL: each removal claims that no verdict and no bit moves. Early forms: S, single, FULL: a stale form is an unsound zero.

## 2026-12-23 08:40Z: early forms in review; the other two building (READREACH orchestrator)

- **PR 9976 (early forms) frozen at 65b1fea8c8, single FULL review dispatched on Opus**, judged low-risk: the diff is small, both new rows go red on named mutants, and nothing outside tests is known to move a bracket (the review is asked to check that). Fable is out until 2026-12-26 15:00Z: no draw, no row. Emphasis: what the PR newly keeps at a parameter's first bracket, and whether `trig_closed` and `reductions` really read none.
- PR 9973 (plain spellings) and PR 9980 (one view of ends) are drafts, still running their suites.
- **PR 9980's dual review is asked of Ev** (Fable's outage): proceed on two Opus reviewers, or wait for the reset. Nothing is dispatched for it until Ev answers.

## 2026-12-23: PR 9976's review in, fix pass out (READREACH orchestrator)

- APPROVE-WITH-FIXES, 0 MAJOR, 4 MINOR, 3 NOTE. Its differential tests found no false zero after a move. All four MINOR taken. **`unbracketed` goes, and a changed bracket forgets everything**: keeping caches at a first bracket lost a refutation main finds, and none of 14,405 logged first brackets had anything to keep.
- Argued down: a private module for `params` and its caches (half the rule enforced, in code PR 9980 is moving).

## 2026-12-23: PR 9976 merges (READREACH orchestrator)

- Fix pass read at a920667b98; every finding taken but the private module. The code came out simpler than the head the review read (a changed bracket forgets everything), so no second review. Verified locally: geom-core's suite at three eps, editor-core's `ci` profile, sixteen mutants. The gate had not run.
- Left over: a value made before a move still reads over the new box, on SYM's `a-parameter-symbol-can-be-bound-at-two-values-in-one-run`.
- **PR 9980's question to Ev is on the PR** (`[ev]`): two Opus reviewers, or wait for Fable. PR 9698's yes was BOXFINISH's, so it is not borrowed.

## 2026-12-23 13:40Z: plain spellings in review; PR 9980's own tests found misses (READREACH orchestrator)

- **PR 9973 frozen at 7e6812b62a, single FULL review dispatched on Opus**, judged low-risk: a removed spelling that mattered makes a read wider, which refuses and does not certify. Fable's outage: no draw, no row. Emphasis: a value with real width and no door, `f64` near a decision, and the three rewritten rows.
- **PR 9980 is not frozen.** Its lane found that a reader taking equal ends for one number is a class, not an instance: `same_point`, `same_frame`, `close_gap` and `vertex_rings` now also ask `Real::same_number`, beside limb 2's memo key and `exact_pair`. The review is to be told the class. At `Interval` the older form of it is filed as `equal-wide-enclosures-are-read-as-one-value-by-six-readers`.
- **PR 9946, its base, conflicts with main in nine files** (noted on that PR for CERTREAD). PR 9980 can be reviewed on top of it but not merged before it.

## 2026-12-23 16:10Z: PR 9973's review in, fix pass out (READREACH orchestrator)

- **NOT-MERGEABLE-AS-IS, 1 MAJOR, taken.** The loops' plain turn refuses a boxed slab less a tilted rod that main's `topo::subtract` builds, door open, at all three ε. The turn goes back, and so does the drift rung's cross (worse plain near parallel, on the same evidence that kept `turn_arms`). The aim's step stays removed. Probes: branch `readreach/review-9973-probes`.
- **The class: a boxed body whose margin holds an opaque node has a real width and no door.** The unit measured "door open" on slabs, bricks and prisms and "no door" at bare `Interval`, and nobody measured the case between. Any row closed because "the door reads it" has to answer for it; both open lanes are told.
- I had called this review low-risk because a lost spelling refuses and does not certify. That held (no wrong answer was found), but the refusal is a body main builds, so it was not a small thing to miss.
- Main is red beside this: the tilted cut certifies nothing since PR 9799 (SPLICE's row, P1). PR 9980's leaf table was measured before it.

## 2026-12-23 19:35Z: PR 9980 reported, frozen at ae2d3b0f44; the pair waits on Ev (READREACH orchestrator)

- **The review waits on Ev's answer alone** (both on Opus, or wait for Fable's reset 2026-12-26 15:00Z), on the PR. Nothing is dispatched until then (protocol rule 12).
- **A certified leaf holds members whose pair walk hands on other face pairs than the witness's.** The lane asked whether that is for Ev. It is not: E6 has a reader own its attempts and record its answer alone (Ev, PR 7700), so which pairs the walk hands on is a route and no decision. ATTEMPTS' P1 row `the-foots-gap-…` holds the fix, and PR 9850's review saw the same on main (17 of 18 leaves, door shut). PR 9980 widens it: the leaf `[0, 0.2]` spans the change at 0.1. **For the reviewers**: is each pair that a member drops there certified apart, or can such a leaf span a real change of topology?
- The lane's row now holds members to the witness's body (cells and exact volume) in place of its record. Accepted for review on that footing.
- Main's red from PR 9799 hides the headline gains on this head; the repair is PR 10148's (SCALAR). With it applied in a scratch tree the lane reads the gains again.
- PR 9973's interim: no spelling is removed after all. The aim's step loses a ray on an opaque-corner slab. Three of its six closures are reopened.

## 2026-12-23 19:30Z: Fable is back; PR 9980's pair is dispatched (READREACH orchestrator)

- Ev, on PR 9980: check whether Fable is really unavailable, and if it is, two Opus reviewers are fine. **It is available** (one subagent served by Fable 5.2 at 19:25Z), so the condition does not apply and the pair runs as the protocol says: one of each, at once, on ae2d3b0f44. The draw is on `analysis/reviewer-compare/readreach-1223`, and this unit records a row. PR 9973 and PR 9976 record none.
- **The lesson: test an outage before planning around it.** I carried a reset time from other tracks' logs for a day and never made the one call that checks it.
- The PR's head is d967795981, which adds only tracker text to the frozen one. The review stays on ae2d3b0f44.
- Noted on BOXFINISH's and EMBEDSMOOTH's logs, which plan around the outage.

## 2026-12-23 21:20Z: PR 9973 merges; PR 9980's lane has tried to break a certified leaf (READREACH orchestrator)

- **PR 9973 (plain spellings) merged at 2aea531bc4**, on the lane's runs, my read of the final diff and a compile of the merged tree. **No spelling is removed.** What lands: why each stays, the class of values that the door does not narrow (on `Real::meet_readings`), two rows on boxed bodies that hold an opaque value, and `spline_trim`'s one read. No comparison row (Fable's outage).
- **The premise of the unit was wrong, and worth keeping as a lesson**: "the door encloses the expression" is not true of a boxed body whose crossings are found by iteration. Three BOXFINISH rows stay open for it.
- **PR 9980: one review is in and its findings are held** until the other reports, so that the second is not steered. The PR and this log say nothing of them till then.
- **The lane's answer on certified leaves, PR 9980**: in the pocket's `[0, 0.2]` one face pair drops, the block's floor against the tool's wall, and the two are 0.22 to 0.35 apart at every member. 290 random planar cuts gave 2,619 certified leaves, 18 across a route change, none across a change of topology. Not covered: curved cuts, more than one parameter.

## 2026-12-23 22:10Z: PR 9980's two reviews adjudicated, fix pass out (READREACH orchestrator)

- **Both APPROVE-WITH-FIXES.** No unsound certificate on a document, and no certified leaf that spans another body (135 leaves over seven documents in one review, 2,619 over random planar cuts by the lane).
- **Taken, from both:** `same_number` answers yes for two reals over one bracket, so `same_frame` reads two axes that move apart as one sheet. It is to be one question whose yes is sound, by the node at `Sym`, asked through one helper. The `Interval` half stays on its row.
- **Taken:** contracts that still say a wrapper answers its inner scalar's ends; a document row that an unsound enclosure turns red; the cost with many moving parameters, measured on a real document; the random-cut adversary as a fuzz row; a *Not yet* in E12 for a selection's arm.
- **Argued down, with a doc fix: the door's ends leave out f64 members at a step.** A member is a real value (E12), and where an argument cancels exactly the door reads the real's side. The lane checks that no reader takes a structural choice from it that builds another body.
- **Agreed:** `an-invalid-value-the-door-reads-defined-and-straddling-…` closes without Ev. E12 already puts validity through the door.
- The pocket's door-shut pin reads (18, 31, 15) against (18, 33, 13) with PR 10148 applied, now merged. To be checked on main alone.

## 2026-12-23 22:25Z: PR 9946 has merged; PR 9980 targets main (READREACH orchestrator)

PR 9980 is retargeted, and its lane merges main in (two conflicts: the gather's row and `topo/src/props.rs`). Nothing outside the unit blocks it now: what is left is the fix pass and its checks.
- 2026-12-24: From EMBEDSMOOTH (PR 10606), a change to a door in this program's `sym.rs` and `sym/read.rs`. `Decide::hull_bound_within` stops at the number and the first-order enclosure, and asks neither the identity test nor the normal form's enclosure; its only callers are the contact reader's bounds, which ask the identity of the form instead (`Decide::free_identity`).
- 2026-12-24: From EMBEDSMOOTH, a fix in this program's `sym.rs` and `sym/read.rs`. A value from `Decide::free_identity` is marked as one whose number is not its node's value (`Sym::apart`), as is every value computed from it, and past the number only a zero the identity test proves settles it. The read door used to meet that number with the node's enclosure, two readings of different reals, and could read a `Zero` where neither is 0: a line up to 1e-4 below its plane over a box read as lying on it (`work/embedsmooth/a-line-off-its-plane-over-a-box-is-read-within-it.md`).

## 2026-12-26 07:30Z: PR 9980's fix pass is done and accepted; two days of main to merge (READREACH orchestrator)

- **The lane finished at 2026-12-24 07:02Z** (head `e188f2a2b5`). Usage ran out, so the report was read today. Nothing declined.
- **Accepted: `same_number` stays its own question**, asked alone at its four sites. At `Sym` over a box it says yes for one node, one point, or equal brackets whose difference is proven zero. That picks one of two spellings of one real, inside E12's structural question.
- **Cost, on a plate of round holes, release build**: about 2 % at 64 moving parameters, 5 to 10 % where one hole's centre reaches 21 of them. The growth is filed as `the-read-doors-cost-a-node-grows-with-the-parameters-its-expression-reaches`. No fix now.
- **Main has 19 files in conflict with the branch**, some in substance (bounds that say their side, places, the tilted cut's own re-pins). The lane merges, says which of the unit's changes main made unnecessary, and takes the leaf table again against today's main.

## 2026-12-26 09:30Z: PR 9980 is merged with main and ready; one more fix from my read (READREACH orchestrator)

- The lane merged main at `1f288813f5`. The PR is out of draft, so the hosted gate runs.
- **My read of the shipped diff found one gap**: `same_frame` stopped refusing an invalid frame when it moved to `same_number`, which says yes to two refusals, and the bound read after it never reads the axis. Found by reading, reached from no document. The fix is with the lane.

## 2026-12-26 11:30Z: the rules moved; the selection's arm is dispatched (READREACH orchestrator)

- **The reviewer comparison ended on 2026-12-24** (`docs/doc-ledger/reviewer-compare-experiment-concludes.md`). PR 9980's reviews were already in, so it finishes as drawn and carries no row. Its draw and reports stay on `analysis/reviewer-compare/readreach-1223`.
- **What PR 9980 is worth has moved**: main's PR 10503 brought the tilted cut and its pocket to the same leaf verdicts by another road. What is left is one view of a value's ends (E12), half the leaves of the gather, and the readers that took equal ends for one number.
- **How it merges**: the lane's local suites cover `20f46413c7`. After its last push (the `same_frame` refusal and six topo rows to the slow set) I need the sweep crate, a compile and lint on the new head, and not a second whole gate.
- **Unit 4, a selection's arm** (`readreach/a-selections-arm`), stacked on PR 9980. Tier: single, full, since believing an enclosure takes more than reading it. It finds out first which makers still matter now that every read of ends is the door's.
- It is the last P1 on the slate. The two lane rows are P2: they are opened, and a successor's unless the arm unit makes one cheap.
- 11:25Z: the account's container limit refused unit 4's session (now archived; it never ran). The lane runs as an agent of this session instead, clone `/root/.local/share/cad-work/rr-arm`.

## 2026-12-26 11:50Z: two rows of main turn on PR 9980 (READREACH orchestrator)

- Hosted slow set on `20f46413c7`: geom-brep's `a_pair_translated_over_a_box_is_never_refused_as_a_miss` and `a_pair_over_a_box_wider_than_its_chart_is_never_refused_as_a_miss` (PR 10933) are red, and green on main alone (`2630c27c99`); run here on both trees. They expect a pair moved with its surface to stay undecided over a wide box, and it now certifies.
- Asked of the lane: that the certificate holds every member, a new witness for what the rows guard, and the whole slow sets of geom-brep, topo and sweep. **The class**: the lane's selection was its own rows and the fast sets, so rows that main brought in with the merge, slow ones above all, were run by nobody.
## 2026-12-26: a selection's arm (`readreach/a-selections-arm`)

The door takes a selection's arm where the value is read. Two places did not conform and now do: `min` and `max` over operands whose ranges overlap and whose difference does not, and the remainder that `Real::left_out` made from its bound's own number. E12's *Not yet* on the choice of arm narrows to an arm chosen by a meet of two readings (`an-arm-chosen-by-a-met-value-is-taken-from-its-expression-alone`). A selector that is zero as an expression still leaves its selection without ends, which no verdict was seen to turn on: recorded on `a-selections-value-over-a-box-is-the-hull-of-its-arms`. (selections-arm lane)

## 2026-12-26 20:00Z: both P1 units are on main; the track is handed back (READREACH orchestrator)

- **PR 9980 merged** at `dfb3edf643`. Over the whole slow sets of geom-brep and topo and the slow sweep tests that were run (913 of the full run, then the 841 others the diff can move), every red is main's, with main's figures. Not run on the final head: sweep's `f64`-only slow tests, editor-core's whole slow set, and the slow sets at the other two eps.
- **PR 11645 merged** at `46ce87ad03`. Its hosted run was green but for a doc link of main's. One repair came after its review: `Sym::left_out`'s `from_f64` carries an `owed` marker, on `from-f64-sites-the-split-left-on-the-bare-door`.
- **Main's editor-core tests did not compile** when 11645 was to land: two files named `editor_core::Frame`, which was gone. PR 11717 fixed it. I merged it before its workspace check had finished (the disk filled, and the command went on past the failure); the check passed on main straight after.
- **Two reds of main found by the sweep run had no row**; they are `main-red-a-flare-on-a-cone-reads-alone-at-its-rim` and `main-red-a-corner-twelve-eps-wide-refuses-a-flush-boolean`.
- **What a successor picks up first**: the two lane rows, which PR 9980 opened.

## 2026-12-28 06:46Z — six rows from BOXFINISH

BOXFINISH was split (Ev, in chat, 2026-12-28), and six rows whose question is this track's moved here with their ids:
- `size-radius-ring-sheet-lifted-and-unitvec2-lifted-are-crossing-doors-beside-the-two`
- `the-lanes-read-a-bracket-two-ways-from-certified-beside-the-bracket-read`
- `a-wrapper-record-carries-a-proof-type-through-the-named-reads`
- `kernel-tests-feed-a-parameter-as-a-wide-plain-interval`
- `the-kernels-symbol-constructor-binds-a-span-of-width-with-no-session`
- `an-outside-consumers-test-build-reaches-the-closure-lifts`
