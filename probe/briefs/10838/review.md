You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10838, at the FROZEN HEAD `6b71a57559ffed19c81d22278cdad671781ca2f4`, against its merge base with main, `3e71880f33c55488235c02453b7d089d030f7d52`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where a face of each of two bodies ends on one circle (a rod's cap edge and the edge of a half ball set on it), the glue door asks how the two faces leave that rim: on opposite sides (they glue as a junction), on the same side, or otherwise. `rim_wedge::touch` cuts the rim at every point where a face's hold on it can change, and reads each piece between two cuts. A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf certifies where both lanes' records match and nothing is left open. The cuts had angles in the circle's own frame, reduced by a floor, so a cut at the circle's zero had the whole turn for its angle over a box, and the door refused. This PR reads the cuts round from one of themselves, finds which edge covers a piece by counting places, and reads every piece before it answers.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by (its section 8 on drawn tests too).
- `crates/topo/src/rim_wedge.rs` whole; in `crates/topo/src/boolean/reduce.rs`, `touch_inside`, `junction_end_held` and who reads a `Touch`; `Azimuth::about` and `Conic::azimuth` in `crates/geom`; `geom_core::k_stats::param_order`; `Evidence` and `Answering` in `crates/geom-core/src/ladder.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10838 --jq .body`, `gh api repos/evgunter/cad/issues/10838/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No pair of faces that glued on main is refused here, and none gets another departure**, but where the body says so ("What moves at `f64`"). One place to look: main read whether two cuts are one by their ANGLE times the radius, and this reads the DISTANCE between two points. Each is on the rim to within the band only, and one face's edges are now read against that face's own circle, so two cuts at one angle may stand up to two bands apart off the rim, in the gap. Draw rims that lean by up to the band, radii that differ by up to it, vertices off the circle by up to it, on both bodies, at eps 1e-9, 1e-6 and the least (1.37e-12). Compare the answers by pose with main's.
2. **The places rest on no cut's being first.** "At one place" is no transitive relation where the band is narrow: a cut within the zero of two others that are themselves apart. The first match is taken. With K = 10 the gap between them refuses; tests, and maybe production, build bands with a smaller K. Can the answer, or the places, depend on the order then? Is a stop's point (the first cut met there) or its angle read later in a way that tells?
3. **The angle on the branch about half a turn is sound over a box**: for a point decided apart from the zero, does its enclosure ever straddle the cut there? By how much must it clear it, and is that what `CoverPlace` decided, for a small rim (radius a few bands) and a large one (1e3 m)?
4. **Coverage by counting.** `Placed::covers` with a ride across the zero, one that starts and stops at one place, two rides that abut, a rim with one cut, a rim with none. An edge that leaves out less than a place of the whole turn; an edge shorter than a place. `CoverTurn` asks past half a turn: is there an edge for which that is near undecided and `from == to`?
5. **What the pieces say** (`of_pieces`): fault, then `NoEdge`, then `Mixed`, then an open piece, then `Unread`, then one departure. Is `NoEdge` true of the whole touch whatever the rest are, for every caller, a fault's precedence included? `NoEdge` beside an open piece leaves the escalation live: is it live in every caller, so that a box which leaves the piece open where a member decides it never certifies? What do the callers do with `NoEdge` where main refused: can a union now go on to a wrong body that main refused?
6. **A piece where one face is left open and the other is definitely off it.** The first face's refusal returns before the second is read, and then the piece counts as open, though it is no part of the touch. Is that reachable, and does it refuse something it need not? If it does, is main the same?
7. **`Touch::holds`** answers as before for a point at a stretch's end, at the zero, inside, and off, with `AtStop` a distance now and `InExtent` an order. A point beside a stop but not at it, in the band's gap. And `touch_inside` now asks `holds` only where an end or a meeting can account for the stretch: does a question that is no longer asked hide anything?
8. **Records.** A box and its member give equal records wherever nothing is left open, and what differs between two members of one box is never silent. The order of places is sorted by insertion: does the sequence of `CoverOrder` verdicts depend on anything but the answer?
9. **The rows can go red** for what their docs say. Two of them are drawn at a seed that varies and also assert how many draws answered, or that each kind was seen.

**Weigh in the style lane:** Q1 (who else cuts a circle at points and orders them: the arc window readers, `stretch_reading`, `chord_join`'s rings, `Azimuth`'s own users), Q2, Q4 (who still speaks of the rim's own zero, of `CoverAbut` or `CoverRide`, of the first piece that answers), Q5 (the module's header), Q7 (`FaceOnRim`, `Ride`, `Placed`, `Rides`, `Places`, `Stop`, `Stretch`, `Round`: eight types for one circle; which earn their place?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws on this head and on the merge base, and mutants for the rows that the author ran none on. The author has run the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/rim-cuts-order` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
