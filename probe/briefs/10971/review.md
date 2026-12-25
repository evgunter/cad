You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10971, at the FROZEN HEAD `2aabaf53b3f9dc79ebdc1f7ac7fa6aa6e6a3ba82`, against its merge base with main, `2154c9bc09389a51f6a37c472b1666ab0284f627`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A Boolean of two solids asks how each edge of one stands to each face of the other, and which way an edge leaves a shared corner. Where a rod (a cylinder) carries a half ball on its cap, the two walls are tangent along the rod's rim, a circle, and the kernel "glues" the pair there as a "junction". Beside the rim every edge of the one lies within the tolerance band of the other's surface, so a reading of the edge against that surface is undecided. Undecided readings that the answer did not rest on stay on the record, and a box of parameters is certified only where none is left. This PR reads such an edge against the rim: the two faces share the rim and nothing else, so an edge of one meets the other face where it meets the rim, or nowhere, and it leaves the rim to its own face's side.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/README.md`, the *one-sided cover* and the clauses about junctions around the new bullet.
- `crates/topo/src/boolean/mod.rs`: `GluedPairs` (`beside`, `cover`, `CoverSide`, `parting_rim`, `junction_at`), `verify_distinct`; `crates/topo/src/boolean/reduce.rs`: `off_the_rim`, `curved_face_arm`, `covering_parents`, `first_landing`, `touch_inside`; `crates/topo/src/boolean/sectors.rs`: `touch_or_departure`, `GluedBeside`, `leaves_the_rim`, `carrier_side_code`, `departure_code`; `crates/topo/src/rim_wedge.rs`: `touch_of`, `Touch`, `is_the_whole_rim`; `crates/topo/src/tangent_line.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10971 --jq .body`, `gh api repos/evgunter/cad/issues/10971/comments`), and the rows under `work/` that it changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Where `parting_rim` answers, the two FACES share the rim and nothing else**, whatever the solids are. Both end on the rim all the way round, one is on a sphere and the other on a cylinder, and they leave it on opposite sides. Look for a pair that passes and shares more, or that a member of a box shares more of: a wall that ends on the rim and has a hole or a second loop near it; a sphere's zone between two close circles; a rod shorter than the band allows; carriers that are tangent only within the band, radii 0.9 to 1.1 ε apart, axes tilted or moved by about the band.
2. **`is_the_whole_rim` is never true of a part**: `touch_of` counts the pieces that both faces end on, on opposite sides, against the rim's stops. Rims cut in many edges by either body, stops within the band of each other, a rim with no stop at all, one missing sliver.
3. **An edge read off the rim gets the answer that its true position gives.** Edges of either face that meet the rim at an end, at both ends, in their middle (no row covers this), that touch the rim, that run near it at a height of 1e-9 to 1e-3 without meeting it, that run along it for part of their length; ends off to the wrong side by about the band. Compare the operations' results with the merge base and with volumes that you know, in both orders, for all three operations: a union, difference or intersection that is built with the wrong volume is the worst find.
4. **`leaves_the_rim` takes the side of THIS vertex.** It asks whether the edge meets the rim "at an end", and not at which: an edge with both ends on the rim, one whose far end is on it and whose near end is within the band of the other wall and off the rim, and a bound that is a piece of a longer edge.
5. **Over a box, what is recorded is every member's.** The rim's meetings are on the record; `None` from `off_the_rim` and `leaves_the_rim` sends the reading on to the older way. Can a box take one way and its member the other with nothing left open? Compare the records of a box and members, wide and narrow, in a turned frame too (`work/boxfinish/which-conic-is-read-across-the-other-parts-a-box-from-its-members.md` is a known cause that is not this PR's).
6. **Nothing else moves**: a pair glued tangent, a junction with a torus or on part of a rim, and every caller of the renamed `beside` read as before.
7. **The rows can go red** for what their docs say. Try mutants: `whole` always true, the kinds' test dropped, the side turned, an inside meeting not taken as a touch, the ends not read.

**Weigh in the style lane:** Q1 (`span_on_rim` beside `span_on_locus`, which takes a closed curve's whole period too; `parting_rim` beside `junction_at` and `cover`; `off_the_rim` beside `touch_inside` and the covered rung it stands before), Q2 (is the one fact at `parting_rim` provable from what the code checks), Q4 (who still says that a junction's edge is read against the surface), Q6.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, draws of claims 1 to 5 through the public Boolean at `f64` (rods, balls, zones and bells in both orders), a few boxes, and the mutants. Don't run whole suites: hosted runs of topo, sweep and editor-core cover this head. `crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs` has builders for these bodies. sweep's whole `all` test binary takes 8.6 GB to build: a small test file of your own in its own binary is cheaper.
- Known, and not this PR's: the document of a rod with a half ball is refused over every box on today's main, by rays that check the result. The author is bisecting that. A debug check of a cylinder and sphere's section panics for a ball a tenth of a millimetre off the axis, on main too (a row).
- Reds that main has too: say so by name, and go on. `a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width` and `a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box` are red on main at 1e-6 and 1.37e-12.
- Push rows and probes worth keeping to `review/half-ball` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
