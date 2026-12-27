(ONEROUND orchestrator) You are the REVIEWER of `oneround/profile-far-arcs` in `evgunter/cad`, draft PR 11879: a profile refuses an arc whose radius is past what the kernel reads at the run's tolerance, and within that every charge for the circle's own rounding goes. A FULL review. Review the FROZEN head `5a4b03fb11c7217ef4a91f792f70b6d8ddac71f3` and nothing later, against `origin/main` at its merge base `16df1621417`.

**What a mistake here costs.** Six charges are taken off readings that say two segments are CLEAR of each other. A pair that crosses and reads clear lets a self-crossing sketch become a body. So a crossing deeper than the tolerance that reads clear, at any size a sketch can have, outweighs everything else you could find. Second comes a profile that a person would draw and that main reads, refused here.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The PR's body (`gh api repos/evgunter/cad/pulls/11879`), and each row under `work/` that the diff touches; `work/oneround/a-profile-arc-is-read-from-its-far-centre-and-charges-the-rounding.md` is the one it closes.
- `crates/geom-core/README.md`, "Float rounding" with "Stored lengths", "Conics" and "Re-posing, never charging"; `crates/profile/README.md`. At `f64` nothing holds, combines or decides a rounding bound.
- `crates/profile/src/seg.rs`: from the building of a segment to `arc_arc`, whole. `validate.rs` and `path.rs` where the diff touches them. `geom-brep`'s `session_box.rs`, `geom`'s `cover/stored.rs`.

THE CHANGE, SHORTLY. ε is the tolerance: a distance under ε reads zero, one over Kε (today 10ε) reads apart, between them it is undecided. An arc is stored by its two ends and its bulge, and its circle's centre and radius are derived. A far centre rounds at its own size, and the profile's readings each took a charge for that. Now a radius past the stored-extent bound (1.0 km at the least ε, 731 km at 1e-9, by `stored_past_reach`) is refused as `ProfileError::ArcPastRoundingReach`, and nothing is charged within it. Whether an arc misses its circle's point nearest a line, or nearest another circle's centre, is read by `misses_nearest` from how the distance rises along the arc at its two ends, where it was read from the arc's middle point.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. **NO CROSSING READS CLEAR.** With a judge of your own in high precision, and draws of your own making: arcs of every sweep from a sliver to a hair short of a full turn, at radii up to the bound, against lines and arcs, both orders and both directions; nearly concentric and nearly equal circles; an end on or beside the other's nearest or farthest point; an end beside the other's centre; sketches drawn far from the origin, where the radius is small and the centre's coordinates are not. At ε 1e-9, 1e-6 and `test_utils::least_eps()`. **The bound is on the radius alone**: what bounds the error of a small arc's circle at 1e5 m from the origin, now that `circle_scale` no longer counts the centre's place?

C2. **`misses_nearest` IS RIGHT.** The rule for an arc of up to a half turn, the rule for one of more, and the hand-over between them, with rounding; its sentence that an end read on the wrong side of the nearest point is harmless, for a line and for a centre, near a half turn and near a full one, and where the other centre is close to this arc's centre or to its end. The scale the rises are taken over in `arc_clear_of_circle` (the other's radius with the arc's reach): what a circle much larger, much smaller, or much further off does to it. What the margin means in metres.

C3. **THE ENDS.** `end_clear_of_circle` and `ChordSide` lost their charges. A stored end stands off the circle it was made on. How far, at the bound, against ε? A table's end may stand up to ε off: is a crossing beside such an end still seen?

C4. **NO BODY IS LOST.** The body claims that no profile with an arc past the bound builds a body on main, by any door. Look for one: every sweep door, a profile used as a cut or as a path, a lofted section, offsets and fillets of a profile, `pncad` and the Python door, a viewer's edit; and any reader that wants a valid profile and no body (an area, a length, a render, an export). The bound falls with ε: at the ε that a user would set, what ordinary shallow curve is refused?

C5. **WHO ELSE READS A FAR CIRCLE.** Arcs that do not come through the door that asks the radius: made by a transform, an offset, a fillet, a split, an import, a section, a scaled instance, `ByConstruction`. Is there a way to a `Seg` whose radius was never asked, and what do its readings do now?

C6. **REFUSALS.** `ArcPastRoundingReach` says what is wrong, what the bound is, and what to do, and each recourse works. Its order against `NearFullArc`, a flat arc read as a line, and an arc whose ends miss its circle. The two `*BelowSceneResolution` refusals: the claim that they refuse nothing that would build.

C7. **OVER A BOX.** At `Interval`, with wide enclosures of the ends and the bulge: a radius that straddles the bound, a sweep that straddles a half turn. Nothing certified that some value in the box denies.

C8. **NOTHING IS LOST** on ordinary sketches: main against head over drawings that a person would make (rounded rectangles, slots, gears, text, a cam, D-shapes, near-tangent joints), 0.1 mm to 100 m, near the origin and far.

C9. **THE ROWS CAN GO RED.** Plant at least: the radius unasked on each way in; the half-turn rule swapped, and one rule for both; the rise's sign turned for the farthest point; the scale of the rises replaced by the centres' distance; `end_clear_of_circle` turned; the slow judged run's bound raised by 3. For each say which row caught it, and whether a fast one did. One that would let a crossing through and that only the slow run catches is a finding to weigh.

C10. **THE SENTENCES NOBODY CHANGED**, in the README pages, `docs/predicate-dimension-audit.md`, the comments and the tracker, that still tell of the charges or of the apex. And siblings: other places that read a far circle from its centre with a charge, or without one and without the bound.

METHOD.
- **You share this machine** (4 cores, 15 GB, about 40 GB of disk free) with other agents. Make your own clone with `local-scripts/new-lane.sh` under `~/.local/share/cad-work/`, detached at the frozen head, with your OWN target directory outside every checkout; the same again for main. Keep every script, log and note in a directory of your own there, and never in a shared scratchpad. Never touch `/home/user/cad` itself, nor another agent's directory. Every cargo command takes a slot: `local-scripts/with-build-slot.sh -- <command>`. One large compile at a time.
- **`topo`'s test build peaks near 14 GB in a plain dev build**, so set `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and build it with `-j 2`. A run that shows only "Terminated" was killed for memory. Probes over the public door build faster as an example against the library in release than as a test.
- Confirm a `Compiling <crate>` line before you trust a run. Launch anything that can outlive 600 s with `setsid`, its output in a file, and poll it in the foreground. Never end your turn with work running. Stop only processes whose id you recorded.
- What the implementer ran is in the PR's body. Run whatever helps you judge a claim, theirs included. Spend most on probes, and on main against head.
- Never build with `--all-features` for a slow run.
- Mark a claim that you only read as read. Rows worth keeping go in your report as code that the fix pass can lift.
- GitHub is `gh api` REST only. Do not read any branch under `analysis/`, nor any branch whose name holds `review-profile-far-arcs` other than your own. Do not push to the unit's branch, open no PR, post nothing, and dispatch nothing.

THE REPORT. Write `review/profile-far-arcs/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-profile-far-arcs-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model, session or tool name in the message, whatever your harness asks for. Push it once, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the body or the rows, or SILENT. The spec is the row that the unit closes, named above.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

When it is pushed, delete your build directories. Your last message is at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts.
