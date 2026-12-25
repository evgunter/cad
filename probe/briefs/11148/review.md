You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11148, at the FROZEN HEAD that your prompt names, against its merge base with main (`git merge-base origin/main <head>`).

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** The kernel certifies a document over a box of parameters: it runs once on numbers (a member, `f64`) and once on enclosures (the box, `Sym<Interval>`), and a leaf of the box certifies only where both runs leave the same record of decisions and the box leaves nothing undecided. To say whether a point of a surface is inside a face, a path is run from the point across the face's edges, and its closest crossing answers. Over a box, a crossing reading may refuse over WINDOWS: "every meeting I did not find lies in one of these". The path reads each window whole, as a meeting at the window's middle with a reach. This PR lets what stood open inside the windows go, where the path answered; and it picks the candidate for the closest crossing off the record, which the next pass then decides against every other.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/region.rs`: `Windowed`, `settled`, `meetings`, `set_aside_unless`, `window_middle`, `on_leg`, `offer`, `side`, `read_path`, `read_leg`, and the callers of all of them. `crates/topo/src/ray_walk.rs`: `Crossings` (`closest`, `turning`, `reach`), `walk`.
- `crates/geom-brep/src/curve_pair/on_surface.rs`: `OnSurface::meet`, and what makes a `MeetRefusal::Windows`: `found`, `windows`, `across`, `w.why`.
- `detached`, `splice`, `supersede`, `steer`, `Pick`, `read_in_turn`, `proved` in `crates/geom-core/src/k_stats.rs`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11148 --jq .body`, `gh api repos/evgunter/cad/issues/11148/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"Every meeting it did not find lies in one of the windows."** The whole PR rests on it, at every member of the box. Go through each way `OnSurface::meet` builds `Windows`. Is there one whose open reading speaks of something OUTSIDE the windows: of a `found` meeting (its side, its place, whether it is one or two), of the edge's own end, of how the pair lies (in one plane or not), of whether the list is complete? Such a reading is now superseded where the path answers, and may be what the answer rested on.
2. **A window is passed over for every point it holds.** `window_middle` and `Square::reach` give a middle and a reach. Does the reach cover the whole window, along the leg as well as off it: a wide window, one round an end or a seam, a curved edge whose image along the leg is not monotone, a leg that is a circle and wraps? `off_leg` and `on_leg == Ok(false)` drop a window without offering it: decided at every member, whichever window that member would have had?
3. **An answer decided over a box is each member's.** With the open readings gone, a leaf certifies on the side alone. Hunt for a box whose path answers IN where a member is OUT, or the reverse: a crossing near the point, inside a window; a window astride the point itself (behind the start of the path); two edges that meet at a corner within a window; a joined path (`Path::Joined`) whose first leg offers only windows, so that the second leg is never read. A wrong certificate is a MAJOR, whether or not a user's document reaches it.
4. **The pick names what the pass then decides, and a different pick changes no record.** `steer` takes the least number, where the scan before kept the earlier of two within the band. Where the box and a member pick different candidates, can both ANSWER, with different hits? The author argues that where three crossings chain within the band, only the graze's reason may differ. Is it then the same end of the attempt (`AttemptEnd`) for the walk, and the same record?
5. **What is superseded was no one else's.** Nothing else asked the same reading and stays silent because of it (`k_stats::leave_once`, a kept or cached section). A refusal that quotes a reading (`reached(why)`, `in_band(diag)`) still finds it where it is expected on the record when the path does NOT answer.
6. **`f64` answers as before.** The author ran 1,110 operations of an earlier review. Its poses do not hold everything: draw faces on a sphere, a torus, a cone and a cylinder, with splines among the edges, and points near an edge, near a corner and near a rim's own seam.
7. **The driven row can fail.** `a_half_ball_on_a_rod_certifies_in_one_leaf` over its half-width, and `a_rod_and_a_half_ball_leave_nothing_open`: by two or three mutants of your own that the body's table does not hold.
8. **`which_edges_a_path_passed_over_is_on_no_record`** and the new sentence in `past_twice_the_band`'s doc: is a path's reading always an attempt of `walk`, in production? Who else calls `read_path`, `read_leg`, `offer`?

**Weigh in the style lane:** Q1 (`Windowed` beside other holders of a detached record: `curve_pair`'s, `ladder`'s, `Sealed`), Q2 (does `settled`'s doc argue what the types could hold: that the `Windowed` of a path and its answer go together?), Q3, Q5.

Known already, no need to report: the ledger number F79 is taken on main and becomes F90; `landings` (test only) settles before it looks at the unread meetings; the branch merges main while you read. Stay on the head you were given.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; a randomized hunt for claims 2, 3 and 6 on region faces alone (topo's unit rows have builders: `off_leg_rows`, `ruled_region_rows`, `sphere_region`, `torus_region`), boxes against members drawn from them; the reading for the rest; the mutants. Don't run whole suites: geom-core, geom-brep, topo, sweep and editor-core are green hosted (19,595). sweep's `all` test binary takes over 8 GB in rustc: `CARGO_BUILD_JOBS=2`, or leave it.
- Reds that main has too: say so by name, and go on. The PR's one conflict with main is in the predicate ledger and says nothing.
- Push rows and probes worth keeping to `review/rays-walk` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
