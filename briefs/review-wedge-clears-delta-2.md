# Delta review 2: wedge-clears (PR 8359), the change of side

You reviewed PR 8359 twice: at `82b76ba8de`, then its fix pass at `29b0908fcb`. Since then the unit has had one more fix pass, two merges of main with rulings on how it composes, and a design change Ev approved. This is the review of all of that. The rules of your first brief hold (`briefs/review-wedge-clears.md`: work alone, message no session but the orchestrator, never name your model, no trailer on a commit), and `docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `20c227cfebd4047d801a79b78485de3211a53b30`**
(`git fetch origin embed/wedge-clears && git checkout --detach 20c227cfeb`). Its last commit is config only (the slow-set list); the code froze at `5cb1723f28`. It is not merged with main past `60b1bd3559` (merge base), and main has moved since; that merge comes after this round.

Read it three ways:
- **The unit as it stands:** `git diff 60b1bd3559...20c227cfeb` (47 files).
- **What changed since you last read it:** `git diff 29b0908fcb 20c227cfeb -- crates/topo crates/sweep/tests crates/editor-core crates/pncad crates/pncad-py crates/viewer crates/geom-core/tests demos/tour docs/ERROR-DESIGN.md .config work/embed work/embedcorner work/green` (main's commits come in through the merges; read the unit's own hunks).
- **The change of side alone:** `git diff b5cfbedd5a 20c227cfeb` against the same paths, after the merge `68a6754c75`.

What happened in between, in order (the program log on main, `work/embed/log.md`, entries from 2026-12-06 22:58Z to 2026-12-14 05:09Z, is the record; read them):
1. **Fix pass 2** off your delta round's union: `briefs/fix-wedge-clears-2.md` (A1–A5, B1–B5, C1–C3, and what was not taken). It was accepted on the lane's report and never reviewed.
2. **Composition with main.** PR 8930 (EMBEDCONE's per-cell floor) made routed pairs, which can only certify or refuse, walk to the pair budget. Ruling A: the routing runs after every distance clear (PR 9028's order). A routed-pair stop on a depth was tried (40, then 80) and dropped: no depth separates a routed pair the certificate certifies late (PR 9056's `A ∖ B`, in `the_corners_bodies_read_their_thin_faces_middles_just_under_its_offer`) from one it never certifies. Head `b014f389d8`: every crossing paid a full pair-budget walk.
3. **The design change.** Three designers, then `[ev]` PR 9184, approved and merged: `docs/DESIGN.md` `[topology.tiers]`, the paragraph **"A pair of cells shown to cross."** Read it on main in full; it is the contract. The build brief is `briefs/build-routed-crossing.md` at `2e3adf8bd4` (items 1–6, rows, the five mutants a–e, gates).

The PR body is the author's account of the head; read it once, as a hypothesis.

## Claims to falsify

1. **Your delta report, finding by finding, and fix pass 2's letters** (one table): fixed, fixed in part (what is left), not fixed, not taken (does the reason hold), or overtaken by the change of side (say how). A1's fast guard for a crossing through a face's inside and A5's skips by name are the two to run, not read.

2. **The reading is the clause, and convicts only what the clause convicts.** `injective::shown_to_cross(a, b, band, inside)`. The lane's account: sides read at nine stations by `implicit_of`'s closed-form signed distance, each decided past the band behind `is_certified`; the shortest pair of opposite stations taken; `x`'s cell placed inside its face from the walk's memo; `where_it_meets` halves the straight path, drops pieces decided past the band, keeps the hull of the rest (a piece kept whole when its value lies within the band or spans no more than it; halving stops when the parameters no longer halve); that hull's image placed in `y`'s chart (`chart_placement`, plane or cylinder) and decided Inside `y`'s trim. **Break it**, in this order:
   - (a) **A valid body told `Crosses`.** Is every quantity an enclosure, rounded outward, at both scalars (the signed distance, the hull's image, the chart placement, the cylinder's angle)? Is "decided inside its own face" a decision about the path or only about its cell's rectangle, and is the straight path in parameters inside the cell? Where is "off what the two cells share" read: does a meeting set that reaches the shared edge, or a shared vertex, fail Inside, or can it pass? Is the side of a cylinder signed consistently across its seam and for a reversed face? A valid body the head tells `Crosses` is a MAJOR; build it.
   - (b) **Nothing inside the band is read, and no length or count decides it.** Name every constant on the path from the stations to the verdict (`SELF_INTERSECTION_DEPARTURE`, the nine stations, the halving's stop) and say for each whether it can change a verdict or only a cost.
   - (c) **The witness is true.** On two crossing rows, take the `SideChange`'s `path`, `sides` and `at` and check them against the geometry by hand (the mitre's: faces (3v1, 1v1), path (1.5708, 0.327)→(1.178, 0.327), sides +0.027 / −0.076).

3. **Mutant c (a side read inside the band).** The lane says c cannot convict a valid body: a sign change inside the band between two faces' interiors is a crossing at ε, and an edge stored ε off crosses only the other carrier outside its trim, so it is refused under c too. Its row for c and d is a dip half a band deep (`Budget { Pairs }`, never `Crosses`), which the clause's last sentence says does not resolve. **Try to break the argument**: a valid body (within the band of tangency, or a shallow-angle near-coincidence inside both trims) that c convicts. If you build one, it is the row c should be red on; if you cannot, say what you tried.

4. **The mutant table** on the head, by definition, each built and red by name, tree diffed clean: a (sides without the trim placements), b (one side only past the band), c, d (the crossing point taken as decided: one point, linear), e (the shared part not excluded). Then two of your own aimed at claim 2(a): each survivor is a finding with the row that should have caught it.

5. **Where it reads, and what it costs.** It is read in `Bound::pair`'s certificate branch on a pair the certificate splits (routed, or meeting at a shared cell), only where no certificate holds. The unrouted walk was measured with a temporary switch and not changed (drum 26.3 → 26.4 s; lune 33.5 → 33.4 s; tour summed walk 68.7 → 65.2 s, verdicts identical). Is the claim "a certified body pays nothing" true at the call? Is there a crossing the clause convicts that the head leaves to the budget because of where it reads (a pair distance splits, not the certificate)? Re-time two rows alone in the gate profile: the drum (`every_drum_of_the_ring_family_holds_in_every_pose`) and one crossing row of your choice, head against the merge base.

6. **No body main certifies refuses; no body the head certifies is invalid.** The lane ran: topo + geom-brep fast at three ε, the fast set of five crates (14,638), the slow set in edited files (171), the tour at 1e-12 (83 / 86, identical to main body by body), all against main `b7aab08552`. Spot-check four tour bodies and the PR 9056 row (`A ∖ B`) on the head. The three rows red on main since PR 8450 (barrel, octagon, support face): still refusing as on main?

7. **The outcome and its consumers.** `Outcome::Crosses(SideChange)`, `BoundVerdict::Crossed`, `Embedding::Crosses(Crossing::SideChange)`, `Crossing` = `Coincidence { faces, stations, distance }` | `SideChange`; editor-core `ClearanceVerdict::Crosses(Box<PassageWitness>)` and its goldens; pncad `ClearanceOutcome::Crosses { sides }`; pncad-py and the viewer; `ShellError::CavityCrosses`. Is every arm reachable and every sentence true of what it reports? The build brief asked for one enum growing so that typed-stuck (`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`) fits as `Refuse(Stuck)`; does it? The names: `SideChange` in code, "passage" in the docs and `PassageWitness`, because topo's boolean trace engine owns `Passage`. One concept with two names: a finding or not?

8. **The sentences.** `docs/ERROR-DESIGN.md` E7, `Embedding::Crosses`' doc, `shown_to_cross`'s doc, the carvetail row's corrected doc (wall 1 ruled, crossing along z = ½ off the seam: check it), the work rows (`a-crossing-between-free-form-faces-that-meet-has-no-side-to-read` new P2; `a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness` closed; the cost row `a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget` rewritten): each true of the head, and each band right by `work/README.md`.

9. **The gates on the head** that a reviewer can run cheaply: `scripts/gates/` whole (as `ci.yml`'s lint job runs it, `GATE_BASE=60b1bd3559`) including `payload-rung-sweep.py --check`; rustfmt; `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`; the doc gate; the endpoint census (`--run-ignored all --ignore-default-filter`; injective.rs 384 reads / 160 asking: does every new read ask?); the fast-set bars (`scripts/check-fast-set-times.py`: 0.25 s file-level, 1.0 s ceiling; seven old rows moved to the slow set with their times: are they the file's own, and are the times true?); `check-slow-set-names`. The hosted run on `20c227cfeb` is the orchestrator's to read.

## Emphasis for the style lane

- `shown_to_cross` and `where_it_meets`: legible without the PR body; one signature for any pair of cells, nothing routed-specific in it.
- The witness types: fields that say what they hold; one name per concept.
- `chart_placement` beside the plane and cylinder chart images already in the tree (the P4 row on five copies of a plane's chart image): a sixth copy?
- Rows ported from the designers' probes that restate each other; temporary switches left in the tree.
- Comments that argue rather than state the invariant.

## Runs

As before: unique signal only. One `CARGO_TARGET_DIR` outside the checkout; gate-profile builds with `CARGO_BUILD_JOBS=3`, one heavy build at a time; long jobs `setsid`-detached and polled in the foreground; never end a turn with background work active. Start a `-delta2` probe branch beside your earlier ones and say which.

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 140 lines, then end your turn. Never name your model. A verdict on the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT); MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR marked DEMONSTRATED or BY-INSPECTION with its defect class; claim 1 as a table; a `## Style` section in the style lane's form; the rubric; what you executed against what you only read; wall-clock time and tokens if your harness reports them.
