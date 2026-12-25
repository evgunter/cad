You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10924, at the FROZEN HEAD `edf0b3a0175cc4e792e8b9a6bce8c7c53e3bf17d`, against its merge base with main, `57e02cb63ecab75222f6190ac0453a4d71e2ada1`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box. A leaf of the box certifies where both lanes' records of decisions match and nothing is left open, and the certificate speaks of every member of the box. Where an edge ends on a face that it touches there (a double root), `curve_face::end_root::end_window` finds a window past the end that holds no other root, and how far the end's own root may have moved (its spread). It finds both by searches. This PR takes the searches' steps off the record, drops the question whether a circle's span is under a quarter turn, and asks once, against the band, whether anything of the span is left past the window.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by (its section on drawn tests too).
- `crates/geom-brep/src/curve_face/end_root.rs`, whole, and who calls it: `curve_face::cross`, and `junction_window` in `crates/topo/src/boolean/reduce.rs`.
- `crates/geom-core/src/k_stats.rs`: `one_sided`, `prove_one_sided`, `OneSided`, `Wanting`, `read_in_turn`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10924 --jq .body`, `gh api repos/evgunter/cad/issues/10924/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **"Whole" against the band loses no root.** This is the heart: where the length left past the window reads zero in the band, the span is said to hold no root but the end's, and nothing reads the rest. The argument: the window's end is decided off the surface past ten times the band's zero, and a point within `d` of the surface has a residual of at most `d + d²/2r`. Check it for every surface the door reads (plane, cylinder, sphere, cone near its apex, torus with a tube near the size of the band, a torus that meets itself), for a line and a circle, and for the metre that turns a parameter length into a length (`end_gap`, `speed_sup`). Then draw against an oracle: other end on the surface, or a second root just before it, at distances from 0.1 to 20 band zeros.
2. **Over a box, the same for every member.** `ran_to` and `run` are lessers of enclosures, and `beyond` a greater. Where the span's box straddles a quarter turn, is the window true of members on both sides, `at` and `run` still naming one point? Is `s_w` with the far end read at `ran_to` the same place when nothing was halved?
3. **What a search ends at is true of every member, whichever step or pivot that member ends at.** `order`, `pivot`, `at`, `spread` and `whole` are all handed on. Follow each to its readers. Is any a name, an order or a "none" that a member could deny with nothing open on the record? The row `a-box-and-its-member-may-halve-an-end-roots-window-differently` says it costs a refusal and never a wrong certificate. Is that so? And is P2 right: does any shape people draw reach it at 1e-6 or narrower?
4. **Every refusal has its reason on the record, and a success has none open.** Walk each way out of `end_window`: `Order`, `Spread` decided against and undecided, `Window` out of halvings at the tail and at the clear end, `LiesOn`, `Whole` in band. The first pivot's reason is what is put on the record where none answers: may that be final (`terminal_sliver`) where another pivot's would divide the leaf?
5. **`Spread` undecided now reaches the caller as undecided.** Who reads `EndRootRefusal`, and does any consumer, message or test still take it for "no window"?
6. **What refuses now and did not** (a length left between ε and 10ε, `f64`): does any body that main builds refuse? Try everyday junctions: a pipe elbow, a rod into a ball, a bell on a rod, a fillet's end, a quarter arc whose length is off by rounding at sizes from 1e-3 to 1e3.
7. **The rows can go red** for what their docs say. The author names six mutants. Try others: `ran_to` read as the span's end always; `beyond` dropped; the clear reading not put on the record; the second pivot's reading recorded beside the first's.

**Weigh in the style lane:** Q1 (`Unfound` beside `EndRootRefusal`, `Found` beside `EndWindow`, `halved` as a flag that picks between two meters), Q2 (the residual's bound is prose: what of it could the code hold?), Q4 (who still speaks of `EndRootRead::Run`, of `covers`, or of a window that is whole only unhalved), Q5.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, the arithmetic and the draws of claims 1 and 2 in geom-brep, the poses of claim 6 on both heads, and mutants where a row looks weak. The author ran the fast sets of geom-brep, topo, sweep and editor-core; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/end-window` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
