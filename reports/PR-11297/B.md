Review of PR 11297 at frozen head 117574de84 (probes: branch review/11297-x, commit "Reviewer probes of PR 11297…")

VERDICT: APPROVE-WITH-FIXES. No MAJOR found. The headline flow works in the real panel (rest, side, front: one mate, 3 pairs, a step each, a pair removed, undo). Conditional on a real gate run: the PR is a draft, and at 117574de84 all 20 CI jobs are `skipped` ("gate ok: success" is vacuous). I ran the default tolerance only.

FINDINGS
1. MINOR, DEMONSTRATED, sure. The order of the first two pairs changes the result, and the body says "It works in either order". Side first (X,X) then the rest (DOWN,UP): the block ends upside down beside the plate (its up = -z, centre (0.045, 0, 0.005)). Front first then rest: it stands off the plate at (-0.05, -0.045). Rest first is right. Cause: a first pair opens opposed (main's rule, README "Two faces picked to meet open opposed"), a joined pair opens as it stands. `x_11297::r2_which_way_a_pair_opens`. Never buried in the 5 orders I tried.
2. MINOR, DEMONSTRATED, sure. Filed row 2 is worse than it reads. Real panel: rest the block, press `flush` then `opposed` on mate 1, then click the two side faces. The two clicks re-seat mate 1: the rest is gone, the block is set against the plate's side, in two undo steps (history 4 to 6), with no notice. Only the quiet prompt says "Picks fill mate 1". This is main's focus rule, but it now destroys the first mate on this PR's ordinary next step. Mend it here, or make the row P1 (it is P2/E).
3. MINOR, by inspection plus the author's own row, likely. "adds nothing" is said of a pair that contradicts. `finer_mate.rs` ("A third side parallel to the second") asserts `Why::AddsNothing` for (BACK_X,BACK_X) after RIGHT_LEVEL, on blocks 40 and 50 mm wide: those faces stand 10 mm apart, so the pair cannot hold, and "to check that the two also meet there, add an assertion" hands the user an assertion that fails. `Why::Elsewhere` ("another distance") exists and is not reached: one_mate.rs:628-636 maps a parallel cut to AddsNothing without asking the distance. Same for (UP,UP) after a rest.
4. MINOR, DEMONSTRATED, sure. A mis-pick gets the wrong reason. Picking the already-rested bottom again with the plate's side says "…what mate 2 brings together stands 90° apart, because the two parts' own angles differ". No angle of either part differs; one face was used twice. Under the same refused draft the panel also shows "slide along the mated direction = 0 m", "not measured: the mate's poses do not evaluate here" and "3 number(s) on freedoms the mates now fix go" (zeros, which the status line now leaves out).
5. MINOR, by inspection, sure of the behaviour. Claim 9: with an offset on the plane mate, `finer_mate`'s new case returns a mate that does not hold `by`. finer.rs:346-353 swaps `asked[nth]` for the edge mate "stood off as its face is" before the check, so the edges end parallel at the offset, not on one line. The kernel row asserts that (foot at 1.25), so it is meant. But finer.rs:296-298, the .pyi and doc.rs still say the mate is "written only where every place it leaves the copy holds both", and Python's `Doc.finer_mate` inherits it. With no offset it is the mate the two say. Flipped sides and the other edge sense: the axis mate's sense is not read into the flag, and the wrong one is refused as Opposite (author's row), which reads right.
6. NOTE, DEMONSTRATED, sure. Three of my five planted faults stay green over the 111 rows of finer_mate, one_mate, flag_and_pivot, placement_editor, group_pick (the app's lib unit rows not run): F2 the 1e-12 rounding filter off (placement.rs:4103); F4 `chooses_sense` without `mate_is_whole` (6065); F5 `together` without `settled ||` (7768). Red: F1 retired numbers always said; F3 an axis tried in one sense only. So F4 and F5 are unpinned or not needed (claim 8).
7. NOTE, DEMONSTRATED. Noise numbers in fields after a removal or re-seat: "-0.045000000000000005 m", "0.29999999999999993 rad" for a typed 0.3, "0.00000000000000012246467991473532 rad". Probably main's formatting, but removal is now an ordinary gesture.
8. NOTE, DEMONSTRATED. A pair picked again on the same two faces writes an undo step and another bundle (copy unmoved).
9. NOTE, by inspection, likely. Claim 4 gap: placement.rs:4100 says a retired constant only when the count of values shrinks. A change that swaps one freedom for another (a pair's kind changed so a spin becomes a slide) would drop a typed number unsaid. Not exercised.
10. NOTE. Claim 8 in the letter fell: the viewer keeps small kind tables. `MateRow::coarser` (placement.rs ~2806: flag→plane, frame→axis), `stand_off_whole` (~7850-7890: which way a frame's z and a pivot's axis run), `loaded_rows` Pivot|Frame (~2771), `opened_beside` Axis (one_mate.rs:117), and the CutOf→Why map (one_mate.rs:628-640).

CLAIMS
1. Held for what I ran: 60 random hand-written cuts of planes (flags and frames; flips inside, outside and whole, on either side; offsets inside): all taken by the door, 33 open as one row, 24 as two, 3 as three, a fresh editor writes the document's bundle each time. Not run: named variables, pattern members, another document's part, Python, an older version, an edit of another copy.
2. Not falsified; read only (finer.rs `apart`, `alone`, and the author's kernel row). I built no kernel probe.
3. Held. 7 removals over flag, frame and pivot with an offset on every plane pair and a typed slide or spin: moved at most 2.3e-16. Picked again: 0. Turned twice: 0. Each row of the 60 shapes removed: under 1e-9, and undo gave the bundle back.
4. Held for what I tried: `px*2` on a slide is named on either pair's removal and on a third pair; offsets written `gap` stay `gap` through two removals. See finding 9.
5. Partly: see finding 1. Bolt, hinge and lid not driven.
6. Partly: findings 3 and 4. The undecided, datum and off-square words pass in the author's rows (in my base run). Pivot and frame parted later: not tested.
7. Held for what I tried: half a pair writes nothing; undo between two picks drops the half pick with a `Reloaded` notice and the next pick starts a new incomplete row; Escape (twice) does nothing to half a pair; one step per pair in the panel. Typed text across a renumbering: by inspection (drafts.rs:2832-2846, a struck row's field is dropped before the rename) likely right, unsure, and still has no row. Focus: finding 2.
8. See 10 and 6, and Style.
9. Finding 5.
10. The removed button and the plane pair that opens as it stands read right. Whether a two-face flag's line can still be reached by an edge: not checked.
11. Finding 6. The PR does not list its 26, so I could not avoid them on purpose.
12. Both rows are true. The first at P2 is right. The second: finding 2.

USING IT (real panel by `Driver`, pictures on lavapipe)
What confused me: the bottom cannot be clicked without orbiting under, and from there the plate's top is hidden, so the rest takes a view change between its two clicks. Pairs 2 and 3 are lit in the same blue, so a row cannot be matched to its faces. A green outline stays beside the plate after a landing and nothing says what it is. "checks: 1 caution" appears after the third pair and the panel says nothing of it. Every pair row offers "plane axis point direction flag pivot frame". A click that lands on an edge makes mate 2 an axis mate, and the next face click says "an axis mate cannot read the flat face `to` held". The header's hover says "One frame mate".

STYLE (exercised Q1, Q2, Q3, Q5, Q6, Q7; Q4 and Q8 lightly)
- ★ Q7, likely. `together` (placement.rs:7683-7823): 140 lines that guess and check senses (set `opens`, ask `joined`, turn it, ask again) and write into the draft's rows while deriving a proposal. I would compute the sense once, in one place.
- ★ Q5, sure. one_mate.rs:25-27 "this module holds no account of its own" beside finding 10's tables and `LEVEL`.
- Q5, sure. finer.rs:296-298 beside the new case (finding 5). Class: any text that quotes `finer_mate`'s contract (ASSEMBLY.md, the guide's `mates_misfit`).
- Q7, taste. `Landed::Written { of: (usize, usize, usize) }` (placement.rs:3482) and `RowKey = Result&lt;(ConstraintId, usize), usize&gt;`: positions and a Result doing a struct's and an enum's work.
- Q1, likely. Two "side as written": the kernel's `written` (finer.rs:631) and the viewer's `written_side`/`as_mating` (placement.rs:965). Also two offsets of one idea: a pair's, and `PairOf.offset`/`written` with `Change::WholeOffset` and `PlacementField::WholeOffset`.
- Q2, likely. `1e-12` (placement.rs:4103) and `LEVEL = 1e-6` (one_mate.rs:123) are absolute, defended by a comment, and unrelated to the document's tolerance; F2 shows the first is unpinned.
- Q3, likely. finer_mate.rs:462 `moved.abs() &lt; 1e-3` holds "keeps the copy where the pairs leave it" to 1 mm on a 40 mm block. The random row takes each pair's sense from what it observes (~931-935), so it cannot fail on a wrong opening.
- Q6, unsure. Disclosed and not scheduled: "a two-face flag's line can no longer be picked by an edge", and "two edges are read one way round".
- Words. On screen mostly plain: "adds nothing to where mate 1 already puts the copy", "these no longer set where the copy stands". Not plain to a newcomer: "held together", "frame mate, which reads an edge and a corner", "set the turn by its number". README: "A row a pair." as a heading, "stood off", "cut", "says" for what a mate fixes; clear once the kernel's words are known, not before.

RATINGS
- Idiom and structure: 3. The kernel side is small and clean; the viewer side grew by trial senses and position tuples.
- Test quality: 3. Through the real door, with a random row; but 3 of 5 faults green, one 1 mm bound, senses adopted from the outcome.
- Honesty of docs and comments: 4. Limits are said plainly and filed; "either order", "no table" and the kernel contract are overstated.

DEVIATIONS FROM THE ROW
Reported: pivot with a flat (filed), edges one way round, focus (filed). Not reported: the order dependence (1); "adds nothing" covering a contradiction (3), which the row's "refused as today" permits but its wording hides; `finer_mate` no longer holding `by` with an offset (5), said under "How it is built" but not as a change of contract.

RAN
`x_11297` (6 rows, default eps, all pass); base and 5 planted faults over 111 rows; 8 scripted walks of the panel with pictures; check-runs of the head.
NOT CHECKED
1e-6 and 1.37e-12; kernel rows; Python; the app's lib unit rows; wasm; datum, pattern, other-document parts; all of placement.rs's diff line by line (about two thirds read), pane/create.rs skimmed.

CORRECTIONS TO THE BRIEF
The viewer is a native egui app, so Chromium and Playwright do not apply; I used the repo's `Driver` and installed `mesa-vulkan-drivers` and `libxkbcommon-x11-0` by apt, as the README names. A release build of the example ran out of memory here; the debug build served. I ran well past two hours, mostly on builds. Available for the re-read.
