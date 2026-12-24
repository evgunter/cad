You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10873, at the FROZEN HEAD `151811090adda0afe3602c44bcbe96c1393b041b`, against its merge base with main, `e8057299fb23c143c6b28fd3506986eb8a522b29`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Every pair of edges in a Boolean and in the census goes through one router, `geom_brep::curve_pair::pose`. For two straight edges it asks first whether they stand apart, by a *parallel margin* (the lines' distance at the middle of their overlap, less what the angle can take off it) and by a *gap* (how far apart they project). A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf certifies where both lanes' records match and nothing is left open. The router read both quantities along the first line alone, and measured from the first line's start. This PR reads them along each of the two lines, and measures each from the other span's middle as well, taking the intersection of the two enclosures.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by (its section 8 on drawn tests too).
- `crates/geom-brep/src/curve_pair/pose.rs`: the module docs, and `screened`, `put`, `beside`, `held_off`, `projected`, `line_line`, `line_conic`, `route`, `OnOneLine`. `BandEdge::parts` where it is defined. `Real::meet_readings` in `crates/geom-core/src/real.rs`, and what it does at `f64`, at `Interval` and at `Sym`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10873 --jq .body`, `gh api repos/evgunter/cad/issues/10873/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`Apart` is never answered of a pair that is not apart.** The router now answers it for pairs where main asked on. Each reading along the second line is taken to hold the pair apart alone. Is that true of the parallel margin, for spans whose overlap on the second line is short, zero or negative, for lines nearly square and nearly parallel, for a span much longer than the other? Draw pairs whose true least distance is known (by an exact or a higher-precision oracle), about ε, about Kε (K = 10) and between, and look for a pair called `Apart` that comes nearer than the band's far edge. At `f64`, far from the origin too: is `noise` charged for the second line's readings as it should be, up to 1e3 m out?
2. **The two anchors read one real, at every scalar.** `foot = c − u × ((c − a0) × u)` needs `u` a unit. Where `u` is an enclosure about a unit, or a rounded one, are the length, the gap and the point still the same real, and does the meet still hold every member? A meet of two enclosures that share no member panics in a debug build: can it, for spans up to 1e3 m from the origin, very short or very long?
3. **`EndToEnd`: yes only where both gaps are zero.** Which pairs were end to end on main and are not now, and the other way? For each, does the route that they now take answer as it should: no refusal that main did not give, no meeting lost or found twice? Two edges in a row that are not quite in line; two that meet at a corner of 90 degrees, of 1e-6, of 179.999; a T.
4. **An open reading is dropped where another settles the answer** (`put`'s stated reason; `ends`' match). Is the dropped reading's question settled for every member of the box, or for the box's enclosure only as this member saw it? Does the first refusal that a caller hands on still name a reading that is live?
5. **The order of the two edges chooses no answer**, for the router's screens. Does it still, for what comes after them (`beside`, `route`, the run's `at`, `on_a.offset`)? The body claims only the screens.
6. **Nothing that main builds at `f64` is refused or changed**, and nothing that main certifies is lost. The author's 1,400 chains are of near-flush blocks, and the 1,600 models hold no two solids in contact. Draw what they leave out: flush and near-flush contacts of prisms with slanted and with acute walls, blocks that share part of an edge, a T of three blocks, at `f64` and over a box; compare with main draw by draw.
7. **Records.** Two members of one box that part are never silent, and the answers `StandsApart` and `EndToEnd` are all that is on the record of the screens.
8. **Price.** The second line's readings and the second anchor cost something on every pair of straight edges. How much, at `f64` and at `Sym<Interval>`, on a body with many edges? A few minutes' measurement is enough.
9. **The rows can go red** for what their docs say. Two are drawn at a seed that varies and also assert a floor on what was drawn (`apart > 1000`, `answered > 100`).

**Weigh in the style lane:** Q1 (who else projects one span on another and reads a gap: `span_reaches`, `OnOneLine`'s other users, the census' own prefilters, `within_band`), Q2 and Q4 (who still speaks of the gap "along the first line", or of an answer that depends on which edge comes first), Q5 (the module's docs under "The router" and "Two lines"), Q7 (`Along`, `OnOneLine`, `Ends` and the tuple that `projected` returns: does each earn its place, and is the second call's thrown-away half a sign of a missing cut?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws on this head and on the merge base, and mutants where a row looks weak. The author is running the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/flush-union` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
