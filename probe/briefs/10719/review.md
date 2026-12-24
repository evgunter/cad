You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10719, at the FROZEN HEAD `cf1145b9a00c49476962f28e536daf6f782b793b`, against its merge base with main, `b704cee45c7dfd5f1a6ad0711ac211d2c8059d78`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** An edge's certificate asks whether a carrier over its span stays within the band of a surface. For a line against a plane that is an affine question: its height over the plane is largest at an end. The within-band reader (`crates/geom-brep/src/within_band.rs`) used to ask the ends for *within* alone, and pass everything else on to limb 2, the enclosure of the distance, which asked the ends again in its own way. This PR gives a line against a plane one reader, `line_on_plane`: *within*, *off* and every refusal are read at the two ends, and limb 2 no longer sees the pair. A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf certifies where both lanes' records match; a question left undecided divides the box.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/within_band.rs` whole, with `line_ends_rows.rs`; `limb2`, `end_undecided` and `as_limb`'s users in `edge_nurbs.rs`; `MarginDiag::{worst, larger, distance}` in `crates/geom-core/src/predicate.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10719 --jq .body`, `gh api repos/evgunter/cad/issues/10719/comments`).

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **The two ends' answers are the line's, for every caller.** The reader serves the pose's `Lies`, the edge certificate and the tangent witness. Is each of them asking about the span it hands over, and does any rely on something that only the old stages gave (a miss at an interior point, limb 2's bound as a number, a refusal of another kind)?
2. **`line_height` encloses the true height at every scalar.** Two readings of one quantity met, over a box and on `f64` data lifted to intervals. Look for data where the meet is empty, where one reading has no value at some member, where a line's direction or a plane's normal is not quite unit, and where `t` is far off. Is the lever (the normal's length) rightly gone: can a frame reach this whose axis is off unit by more than rounding, over a box above all?
3. **Nothing that was certified refuses now, and nothing that was refused passes wrongly.** The author counted 1.77 million questions at ε 1e-9 with both readings, and found 25 lines standing exactly ε off as the only loss. What did that count not contain? Try lines and planes of your own: short and very long spans, origins far away, slopes at the band over the length, over a box with the line moving, the plane moving, the span's ends moving, and all of them together; at ε 1e-9, 1e-6 and the least (1.37e-12).
4. **The refusal names the end that no smaller box can decide**, and the drive then acts on it: an end wholly in the band's gap first, then one measured past zero, then one whose enclosure reaches zero. Is `terminal_sliver` what that needs at every scalar? Can two ends of one line lead the drive to divide a box that no division decides, or to stop on one that a division would?
5. **The record.** An answer leaves one verdict, a refusal the recording of the end it rests on. Can the `f64` lane and the box lane leave different records for one question where both answer? Does something read limb 2's old predicate name (`SectionLimbRead::HullValue`) for a line against a plane: a match, a pin, a story, prose?
6. **The signed height is what is decided** (the body says why). Its margin then goes on as a signed reading in *within* and as a distance in *off*. Does a reader of either compare, order or print them as if they were the same thing?
7. **The new rows can go red** for what their docs say. One guard is declared to work at ε 1e-6 alone; is that true, and is there a smaller row the author missed?

**Weigh in the style lane:** Q1 (is there another place that reads a line's height over a plane in its own way, besides the pose's `plane_line`, which the next unit moves here?), Q4 (who still cites `measured_ends`, `line_plane_ends`, the stall of a line, or limb 2 as the reader of a line's end), Q2 (docs longer than what they defend), Q7 (a tuple of `(Result, Detached)`, a numeric `rank`, two `Ends`-like names).

**Known, and cured in the fix pass:** at a point scalar an end whose height has no value (line data that is not finite) is told as `KernelLimit` with a NaN bound, where limb 2 used to refuse `CarrierEnclosure`. The author reads that no kernel door reaches it, only a direct call of `analytic_edge_limbs`. If you find a door that does, that is a finding.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws on this head and on the merge base, and the mutants of claim 7. The author and hosted CI run the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/line-on-plane` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
