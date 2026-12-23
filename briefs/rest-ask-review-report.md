**PR 10220 at the frozen head `ea09d8b2a5`. Verdict: NOT-MERGEABLE-AS-IS.** Two MAJORs, both demonstrated on valid bodies of ordinary size that embed with the rests off, and both also present with PRs 10102 and 10176 merged in. MAJOR 1's cause is found, and a one-line change to the cut mends it in an experiment. The asking itself is sound: I found no returning edge wrongly accepted.

Probes: `embed/rest-ask-review-ebeaf1` (`ca7e4248cd`).
- `crates/sweep/examples/rest_ask_review_probe.rs`: bodies by family.
- Two `review_*` rows in `near_run_bodies/rows.rs`: a ridge against its closed form.
- Planted faults, picked at run time by `PROBE_MUT`.

**Trees.**
- *Head*: `ea09d8b2a5`.
- *Landing*: head + 10102 (`63cbac3231`) + 10176 (`77e6a9c8ba`), three small conflicts in `part_distance.rs` resolved by hand. 10105 is left out: it changes `PartAt::Edge`'s signature, which the ask uses, and says it moves no answer. **So the ask needs a code change when 10105 lands.**
- *Main's verdict*: head with no rest asked and the old quarter-reach guard put back (`PROBE_MUT=rest_off,quarter`). I built no separate main. The runs marked "off" have no rest asked, with the new guard. MAJOR 1's cone, countersink and teardrop figures are against "off"; the lens, ogive and apple families were also run as main's verdict.

## MAJOR

**MAJOR 1. Small turned parts are refused. DEMONSTRATED. Code. (claim 5 falsified)**
A bored and countersunk disc (cone seat into a cylinder bore), and a cylinder with a cone tip, each a full revolve, eps 1e-9, as built and in 7 turned poses:

| body | size | off | on, head | on, landing |
|---|---|---|---|---|
| countersink | 20 mm | 8/8 embedded | **6/8 refused** | 6/8 refused |
| countersink | 10 mm | 8/8 | **6/8 refused** | 6/8 refused |
| countersink | 5 mm, 2 mm | 8/8 | run cut off | 7/8 refused each |
| countersink | 50 mm, 1 m | 8/8 | 0 refused | 0 refused |
| cone tip | 5 mm | 8/8 | **5/8 refused** | 5/8 refused |
| cone tip | 2 mm, 1 mm | 8/8 | run cut off | 6/8 refused each |
| teardrop (cone + arc) | 10 mm, 5 mm | 8/8 | not run | 7/8 refused each |

- Also refused (head and landing): shallow lenses turned from arcs centred off the axis, rim radius 1 m and 2 mm or 20 mm thick, and the same scaled down (44 of 64 `lentil`, 4 of 8 `spin-biconvex`). True spherical lenses are fine.
- The refusals are `BandGap` or `BracketBudget`, naming a straight or meridian edge against the neighbour round face. The head ends right, at 10.94 eps, and the rest truly clears.
- **The size at which it starts is the same at eps 1e-6, 1e-9 and 1e-12** (landing), so it is about metres and not the tolerance.
- **Cause, verified by experiment.** `read_to_face` halves a cell across `u` where `u.1 - u.0 >= v.1 - v.0` (`part_distance.rs:1329`; `cell_halves` on 10176). On a cone or cylinder that compares radians with metres, so a small part's cells are halved round the axis again and again, until the cuts stall or run out. The same file already has the right cut, `across_its_longer_side` (:3371), which the wholeness search uses. With it in `cell_halves` on landing, nothing in these families is refused: countersink 168 of 168, cone tip 168 of 168, teardrop 161 of 161 finished before the time limit, `lentil` 64 of 64, `spin-biconvex` 8 of 8. Cost over five families: the same or slightly less.
- The line is on main too. The wiring is what makes it cost valid bodies.
- Not checked with that change: whether anything else moves, or the existing rows.

**MAJOR 2. The question panics on a wedge that holds an apple-type spindle sheet. DEMONSTRATED. Code. (claim 5 falsified)**
- A goblet cut to a wedge of 1 or 4 rad, 1 mm to 1 m: **112 of 112 panic on head**; landing 12 of 12. Off, 10 of those 12 embed and 2 are refused.
- A plain apple arc revolved part way: 12 of 12 panic on head and on landing; main's verdict is `Embedded` on all 12.
- Message: `cell_region.rs:264: a point held on its face's carrier (constructed as a station of the face's own stored chart) reads Err(Indeterminate { margin: -5.18e-9 … "held_on_carrier" })`.
- By inspection, not traced: a head places its foot by `Regions::side` (:1773, :2113), and beside an apex the chart place found may be off the sheet, which `Held::check` rejects. The check runs where debug assertions are on, this workspace's release profile included. Where they are off, the station would be placed unchecked.
- `RestAsk` makes that call reachable from `clearance::embedded`, a public door.

## MINOR

**M1. The PR body and the P0 row say too little is lost. Doc or claim.**
- "What it refuses that main embeds: all are thin by one tenth of the band at most" is false (both MAJORs). So is the newer row text at `7b993fb606`: "No valid body that finishes is known to be lost, but for one shape".
- On head, without 10102, part-way revolves of a lemon (12 of 12) and an ogive (14 of 14) are refused; landing embeds them all. The body says it lands after 10102 for *cost*. It is needed for *verdicts*, and should say so.

**M2. "It is PR 9619's ruling at work" is not what 9619 says. Contract.**
- 9619 says every body is certified whose points within the band are one piece at each shared end and not the whole edge. An edge peaking at 10.5 eps meets that: a head may stop at 10.2.
- Measured on a ridge between two shared vertices, three poses each: peaks 10.1 to 10.95 eps refuse `WholeEdge`; **10.99 is accepted**. So the bar is the guess's window (about 10.97), and not the level 11.
- The third listed shape (rises to just under 11 eps, dips, then leaves) is not "all head": it has a head through the dip and a rest. It refuses as a `Sliver`, because the head stops at the first place in the window (8 cases in 943 ridges).
- The bodies are negligible. The reason given is not: either the text or the ruling needs the sentence.

**M3. Two refusals say what is not so. API text. BY-INSPECTION (claim 8 falsified).**
- `HeadFloor`: "to a piece that does not halve, so the f64 grid itself is the bound". A head also stops there by `gives_up` (:1713, :1842), on any undecided piece up to an eighth of eps (1.25e-10 m), which halves many times over. `RunStop::Floor`'s own doc says so; `CellBudget::HeadFloor`'s doc and text do not.
- `RunFloor` for a rest: "a part of one face's boundary that does not meet it". A rest's edge does meet it.
- Class: `NearPart`, `Sliver::near`, `BandGap`, `BracketBudget` and `RunFloor` all still define the part as one that does not meet the shared cell. `BandGap` and `BracketBudget` also give "the least distance of the part Edge(e)", which for a whole rest edge is 0; the bracket is of the rest alone. `NearPart::length` does not say what a `WholeEdge`'s pair is.

**M4. Thin lens prisms are refused. DEMONSTRATED. Code.**
- Two arcs, or an arc and its chord, over 1 m with a sagitta of 0.2 to 0.6 µm: `BandGap` in some poses, on head and landing; main's verdict is `Embedded` on the two-arc ones, "off" on the others. MAJOR 1's change does not mend it. Under a micron thick, so MINOR.

**M5. The tracker (claim 10). Doc.** At this head two P1 rows were open that each say the wiring waits on them, and neither is in the PR's "What stays open": `an-edge-on-a-revolved-faces-own-axis-…` and `a-circle-edge-on-the-lofted-leafs-…`. The first row's cone shape now embeds on head in my probes; its spindle half still refuses without 10102. The curved-pair and sliver rows were closed on the branch while I worked.

**M6. No row holds a small body. Test gap.** MAJOR 1 is invisible to every row and to the tour, which hold sizes near 1. It wants a row by size, 1 mm to 1 m, in turned poses.

## NOTE
- No hosted test job shows on this head (one "merge ref" check only). The checks are local, on a commit before it.
- The guard that a reach reads above zero is read by nothing: dropped, the two rows I ran stay green.
- A head's word can be wrong: `Inside(Floor)` was printed for heads ending at 10.94 eps. `short_head` asks again and is right.

## Claims
1. **Held**, by reading and the unit row; both-ended, closed and seam edges ran in the probes. A window read through a motion: read only.
2. **Held.** Every rest must clear before wholeness is skipped, so a point past the band exists. Asking wholeness as well changed nothing in its row.
3. **Held.** 943 ridges with depths from 0.5 eps to 1 mm: every accepted edge has a stretch past the band and no return after it. Refusals name the edge.
4. **Held**, by its row at 0, 0.999 of the band, mid-slack and 0.5 m, and by the ridge peaks above. I did not probe your exact stop heights one by one.
5. **Falsified** (MAJOR 1, 2, M4).
6. **Held.** `self_intersection` and the shell's gate ask at `Interval` or `Sym` over it. No production caller asks at `f64`.
7. **Held.** I re-derived the proof, the torus on its axis and at the tube's centre included. A set round the tube is still connected, so if it misses the trim it lies on one side.
8. **Falsified** (M3). Matches are complete; units and predicate are right.
9. **Could not tell for the tour**: not re-run. On my bodies, landing against off: vase 19.9 s to 2.9 (42 bodies), countersink 5.7 to 2.1, egg 19.0 to 11.6, thin ring wedge 15.8 to 2.0 (one body 7.4 s). On head the dear readings are a meridian circle against its own torus (single rests to 1.3 s) and a line against a spindle. 10102 and 10176 do not make the vase or the ring cheap.
10. **Falsified in part** (M5).
11. **Held.** See Mutants.
12. **Falsified** (M1, M2, M3).

**Mutants**, 10 to 12 rows each. Red: ask not made; one end only on two-ended edges; start end only; `NoRest` as clear; short head tested at the level; short head never told; asked at every scalar; spindle read as one piece; quarter guard restored. Green: reach guard dropped (NOTE); wholeness asked too (cost only). The PR lists no mutants of its own, so I took them from the rows' "Red where".

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8.
- **Matters most. Q1, sure.** Two ways to halve a cell in one file: by chart units (`part_distance.rs:1329`) and by length in space (:3371). The second's doc gives the reason the first is wrong. Look for other `u.1 - u.0 >= v.1 - v.0` in the walk.
- **Matters most. Q5, sure.** `StrangerPart::Edge` now means a part or a rest, and nothing in the refusal says which. M3's wrong sentences follow from that.
- **Q1, sure.** `rest_rows/neck.rs:46,60,67` (`turn`, `mirror`, `PLACES`) is a new copy of `near_run_bodies/rows.rs:50,66,74` (`turned`, `mirrored`, `POSES`): same axis, angle and five poses. Many `sweep` tests hold another.
- **Q1, likely.** `clearance.rs:565` `rest_reads` (test support) repeats the ask's split-then-read loop, so rows on it do not test `ask`.
- **Q4, sure.** `near_run_bodies/mod.rs:7` still says "the two asks alone". `near_run.rs`'s module doc speaks only of parts that do not meet.
- **Q7, likely.** `ask` is about 150 lines with seven refusal shapes, and the wholeness block is now a tail behind `if !searched { continue }`, with `searched` naming the case that has not been searched yet.
- **Q3, unsure.** `a_thin_slabs_end_face_is_read_whole.rs:112` writes `LEVEL = 1.1` by hand, and its slabs stand at 1.002, 1.01 and 1.2: none sits where the bar really is (about 1.097).
- **Q2, unsure.** `short_head`'s doc is longer than its body and explains two readings that may disagree.

## Spec deviations
- Reported: stand-down at box scalars; no records handed in; built on 10124.
- Not reported: the `WholeEdge` bar is not the level (M2); needs 10102 for verdicts (M1); breaks on 10105's signature.

## Rubric
- Idiom and structure: 3. One clean decision point (`RestAsk::at`), but a second way to cut a cell went unnoticed.
- Test quality: 3. The rows go red under every fault that matters, but none varies size.
- Doc and comment honesty: 2. Careful prose, but the central claim of what is lost is wrong, and two refusal texts are untrue.

## Executed, and only read
- **Executed**: about 60 body families on head, landing or both, on and off; eps 1e-6 and 1e-12 on 5 or 6 families; 943 ridges; 11 mutants; the cut experiment on 7 families.
- **Only read**: the tour's figures, `sweep`'s 622 rows, clippy, `editor-core` and `pncad` tests, PR 10105.
- Some families hit my time limit and are partial (`rod`, `fillet`, `elbow`, `rev-fillet`), so small fillets and thin elbows are thinly covered.
- Wall clock: about 1 h 30 min.
