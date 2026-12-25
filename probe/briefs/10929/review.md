You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10929, at the FROZEN HEAD `065fd10ecc2989b15b1a2d869c1f22debca31d47`, against its merge base with main, `014d6af59afcd4d0a9ce1a2ee9c46d3202545cb1`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** `topo::split` cuts a body by a plane. On each face it pairs the crossings of the face's boundary with the plane, and joins each pair by a chord that runs along the section, unless an edge of the body already runs along the section between the two: that edge then stands in for the chord. Main asks only whether such an edge lies in the plane. On a round wall the plane's section is a conic, two arcs of which join the same two crossings, so an edge in the plane may be the wrong one. This PR also asks whether the edge leaves its crossing the way that the pairing's section does (`runs_as_paired`, by `arc_leaving_as` and the pairing's `Leave`).

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/chord_join.rs`: `SegmentEdge`, `runs_as_paired`, `between_edge_is_section`, `arc_leaving_as`, `Leave`, `same_site`, the plan that asks `SegmentEdge::is`, and the reading of which side of a divided ring holds the outer loop (`reading_sides`). `crates/topo/src/splitting/join.rs`, whole.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10929 --jq .body`, `gh api repos/evgunter/cad/issues/10929/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The edge that stands in is the arc that was paired.** This is the heart. `runs_as_paired` reads the edge at the start of `between`, with `leave.from(he.prev, face)`. Is that half always one of the pair's two, with the direction that the section leaves THAT crossing in, whichever of the two crossings the edge starts from, on both adjacency sides that the plan asks about, and after an earlier pair of the same face has been joined (halves split, sites with several halves at one point)? Find a pose where the edge that is asked and the direction it is held against belong to different crossings.
2. **The `ccw == (between == he_plus)` reading** holds for a carrier stored either way round, an edge stored reversed, a wall seen from inside (a bore) and from outside, an ellipse (a tilted plane), a torus or a cone wall. Draw it: walls with an edge in the plane on the section's own side and on the other, each way up, each way stored.
3. **What passes unread is right**: a line, an edge that is closed at one site, and any carrier that `section_conic` does not know (a spline edge in the plane on a spline wall: `Ok(true)`). Can two spline arcs in one plane join the same two crossings?
4. **Nothing that main splits right is split differently or refused now**, at `f64`: splits of drums, rods, stacked and stepped walls (cylinder on cone, cylinder on torus, a fillet's edge circle), half and part turns, cuts exactly at an edge that two walls meet in, at a chamfer's circle, at a pocket's floor, roof or side. Compare the halves with an oracle (volumes, `validate_geometric`), on this head and on the merge base. The near-tangent exit (`JoinError::SectionDepartureGrazes`, `Escalated`) is new here: which bodies refuse by it that main cut?
5. **The single chord walls off a sliver "so nothing is read"** (the two doc edits about the ring's own edge standing in). Is it true wherever one chord is minted on a divided ring, whichever of the ring's pieces holds the outer loop, now that the wrong arc no longer stands in?
6. **Over a box**: the reading is on the record and asked the same way in both lanes. Could a box where one member's edge leaves the other way certify?
7. **The rows can go red** for what their docs say. The author names two mutants. Try others: the sense flipped, `he.prev` read as the other crossing's half, `same_site` always false.

**Weigh in the style lane:** Q1 (`runs_as_paired` beside `between_is_segment`, `between_edge_is_section` and the boolean's `Locus` arm: does the boolean have the same fault by its own road?), Q2 (the enum's doc and the two "nothing is read" comments), Q4 (who else believed that an edge in the plane is the section), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time (sweep's `all` test binary takes about 9 GB in rustc). Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, the draws of claims 2 and 4 on both heads, and mutants where a row looks weak. The author ran topo's and sweep's fast sets; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/stand-in` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
