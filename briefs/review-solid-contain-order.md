(ONEROUND orchestrator) You are the REVIEWER of `oneround/solid-contain-quotients` in `evgunter/cad`, draft PR 11880: which of two crossings a ray makes first is read off the surfaces, and `solid_contain`'s last two charges that divide by what may vanish go. A FULL review. Review the FROZEN head `41a5e69c0b624bbbb210f36a57ad11f51f31d51f` and nothing later, against `origin/main` at its merge base `bc19e36a7bc0c3e2ec39dcfd13cdc5c13600a2ba`.

**What a mistake here costs.** `point_in_solid` decides by a ray's crossings whether a point is inside a body. Booleans, splits and every check of a finished body stand on it, and a wrong answer is silent: a block vanishes from a union. A ray set aside costs only another ray. So the claims that end in an answer are the ones to spend your time on, and one point answered wrongly outweighs everything else you could find.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11880`), and each row under `work/` that the diff touches, with `work/oneround/a-ray-orders-two-crossings-by-advances-that-its-incidence-rounds.md`.
- `crates/geom-core/README.md`, "Float rounding" and "What an enclosure lets a reader claim". At `f64` nothing holds, combines or decides a rounding bound: a chain is short enough for the admission floor (`32·u·D`), or it is re-posed.
- `crates/topo/src/ray_walk.rs`: `OnRay`, `Crossings::first_count_as`, `first_cluster`. `crates/topo/src/solid_contain/along.rs` and `torus_ray.rs`, whole. `solid_contain.rs`: `ray_crossings`, `reach_margin`, `pair_as`, and what the diff touches with its callers. `side_reader.rs` as a caller of the count. `geom-brep`'s `implicit.rs` and `quartic.rs` where the diff touches them.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, between them it is undecided. A ray's crossing with a surface has an advance along the ray, good to a rounding over the sine at which it meets the surface, so two advances close together may stand in the wrong order. The unit takes an order in one of two ways, and otherwise none. *Along the ray*, by the two advances, where the lengths that they are read from, each over its sine, add up to no more than the run's rounding reach `R` (the README's "Stored lengths" and "Re-posing, never charging"). *Off the surfaces* elsewhere: how far each crossing's place stands off the *other* surface, where both say it past the band. What is not ordered is summed as one cluster. The torus's roots are placed by the quartic, counted at the turns of the tube's elevation, and the reach of a root is read by the carrier's bend.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO POINT IS ANSWERED WRONGLY.** By an exact oracle of your OWN, for whole answers (all rays of the schedule allowed), at `f64`, at ε 1e-9, 1e-6 and `test_utils::least_eps()`, with bodies at the origin and out to 300 m. Aim at what the change is about: two surfaces crossed closer together than their advances round to, one or both met shallowly; plane with plane, plane with each curved carrier, and two curved ones; thin wedges, thin walls, nested and nearly touching rods and rings, a cone near its apex, faces that share a carrier. Main answers some of these wrongly, so compare main with the head: a point right on main and wrong on the head is the worst finding you can make.

C2. **BOTH READINGS, OR NO ORDER** (`along.rs`, module docs and `past`). The argument is that a crossing's place is read off the other surface to `δ·b/a`, so that the larger of the two readings is the bad one, and that where the smaller is decided the larger has its true sign. Is that so with curvature, where the two sines differ by many orders, where the two surfaces cross each other between or near the two places, and where a place itself is off by more than its stretch is long? Along the ray, the claim is that two advances whose levers add up to at most `R` share one headroom `(K − 1)·ε`, so a gap read past Kε has its true sign. Is each lever all of what its root is read from, for each carrier and for the torus's quartic, with the lengths taken from the world's origin? Is the sine read at the place good enough to divide by, where the root is near double? Can the two ways be definite in opposite orders? `past`'s margin is built from both ways by `min` and `max`: does a definite sign of it mean what `OnRay::past` promises?

C2b. **NO SITE HOLDS A ROUNDING BOUND** at `f64`: nothing in the diff reads, combines or decides one, whatever it is spelled with (a count of unit roundoffs, the admission floor or its budget per metre, a slack handed along with a hit).

C3. **THE STRETCH** (`Run`, `halves`). About each crossing there is a stretch of the ray that holds no other crossing of its carrier, and there a place's distance off the carrier has the sign of being past. Take each carrier in turn: both nappes of a cone and a ray through or beside the apex, a wall met by a ray nearly along its axis, a sphere and a wall grazed so that the discriminant is just past the band, a torus with two, three and four crossings and with two that nearly merge. Is the place half way between two roots on the right side of both when both are badly placed? What is read outside the stretch goes by the advance: can that be wrong?

C4. **A SUM HIDES NOTHING.** A cluster of crossings that are not ordered is summed, and the count goes on where the sum is zero. Find a body and a ray for which the sum over an unordered cluster answers, and the answer is not the point's side. Look at three or more crossings, at an order that is shown for (a, b) and (b, c) and not for (a, c), at faces of two shells, and at a crossing whose face is met twice.

C5. **WHAT STILL GOES BY ITS SPAN**: a cone's root whose side is not read, a spline's root, and a place that waits (`past_place`). What order can be wrong there, and does the body say so?

C6. **THE TORUS** (`torus_ray.rs`, `quartic.rs`). The count of crossings at the turns is right, and no pair is missed or invented, at any distance and incidence, near-double and near-quadruple roots included. The place of each root is within what its readers assume.

C7. **THE REACH** (`implicit_bend`, `reach_margin`). How far a root could lie from where it was placed, against a trim, is read by the carrier's bend on the way to it. Is the remainder a bound for each carrier, over the whole of the way? Can a point of a face be read past its trim, or a trim's point be read clear, where the carrier's slope at the root is near zero?

C8. **NOTHING IS LOST.** Points, bodies and Booleans that main answers rightly are answered here. Rings a few Kε thick, rods through rings, nested walls, and the side reader (`side_reader.rs`), where two crossings that share a cluster can now set aside a ray that was read. Count what is lost on the way to an answer too: rays set aside per point, and time.

C9. **OVER A BOX** (`Interval`, and a box over a dimension) no certificate is given that a member contradicts. The order takes the value channel and the middle of a root (`halves`): is a choice made there ever a claim?

C10. **THE ROWS CAN GO RED.** Plant at least: one reading in place of both; the least in place of the greatest off the surfaces; the levers' condition left out, and each lever asked alone; the lengths taken from the ray's origin; the stretch's ends exchanged, and left out; the climb's sign turned for one carrier; the advances put back for two planes, and for a plane against a curved carrier; a pair of the torus's crossings dropped; the bend left out of the reach. For each say which row caught it. One that would answer wrongly and that no fast row catches is a finding.

C11. **THE SENTENCES NOBODY CHANGED.** Prose here, in other crates and on the tracker that still says that advances are ordered to a rounding far inside the band, that an edge hides a wrong order, or that the torus's roots carry a charge. And siblings: another place in the kernel that orders two places along a line by quotients, a sector's or a trim's walk included.

METHOD.
- **You share this machine** (4 cores, 15 GB, about 40 GB of disk free) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same again for main. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory. Probes over the public door build faster as an example against the library in release than as a test.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- What the implementer ran is in the PR's body. Run whatever helps you judge a claim, theirs included. Spend most on probes, and on main against head.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`, nor any branch whose name holds `review-solid-contain-order` other than your own. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/solid-contain-order/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-solid-contain-order-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body or the rows, or SILENT. The spec is `work/oneround/solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish.md` and the row named above.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
