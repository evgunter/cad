You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 10738, at the FROZEN HEAD `b739c2110ff2685abbc416dca24e4ff3d93f46da`, against its merge base with main, `faf799acdb1beccadf24628d701f0694453e4fe7`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** `curve_face::pose::plane_line` says how a straight edge's run sits against a plane: clear of it, along it, or crossing its carrier at one root. It asked whether the line is parallel to the plane first. A model is driven in two lanes, `f64` and the symbolic interval scalar over a parameter box, and a leaf certifies where both lanes' records match and nothing is left open. An edge that is parallel at the nominal and nowhere else left that first question open on every leaf that holds the nominal, though its offset said plainly that it stands clear. This PR asks one question, "does the run lie along the plane?", through the reader door (`k_stats::read_in_turn_with`): the offsets at the two ends first, and the drift only where they do not settle it.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/geom-brep/src/curve_face/pose.rs` (`plane`, `plane_line`, `axis_drift`, `axis_offset`, the poses' docs), `curve_face/cross.rs` where a pose is taken up and where the span's ends are read, the new rows in `pose_rows.rs`; `read_in_turn_with`, `Answer`, `Says` and `Unanswered` in `crates/geom-core/src/k_stats.rs`.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/10738 --jq .body`, `gh api repos/evgunter/cad/issues/10738/comments`), and the rows under `work/` that it adds or changes.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **`Apart` in place of `Isolated` with its root off the run changes no consumer's answer.** The body's table says so for every caller; the author missed four at first. Look for a fifth: a reader of a pose's kind, a cache keyed by it, a message, a record that depended on `Isolated` having gone on to place its root and read the ends.
2. **The record says only "along the plane, or not", and this hides nothing.** A box may answer by the drift where its member answers by its ends, and the two records are equal. That is right only if no caller tells the two apart, or if whatever tells them apart reads and records it itself. `cross` is said to do that at the ends, on the same offset. Is it the same offset, bit for bit, in both lanes? Is there a caller of `pose` alone whose answer differs between `Apart` and `Isolated`? If there is, two lanes answer differently with equal records, and a false certificate follows.
3. **An open question stays open where it must.** Look for a run that is answered here and was refused before and should be refused: an end in the band's gap, both ends within the band on opposite sides, a run whose ends straddle the plane inside the gap. 23,280 boxes went from a refusal to an answer; draw your own against sampled members, at ε 1e-9, 1e-6 and the least (1.37e-12).
4. **The refusal the drive acts on.** The door calls a question terminal only where every attempt ended terminal, and keeps the first ending's reading. Can a line's ends and drift lead the drive to stop on a box that a division decides, or to divide one that none does? And the refusal is named `PoseRung::AxisParallel` even where the reading kept is an end's offset: does a message, or a reader of the rung, then say something false?
5. **The fault cannot happen.** `Unanswered::Unrecorded` ("a line's ends read apart against a plane by more than it drifts between them") is told as a kernel fault. It follows where neither the ends nor the drift answers and nothing is in band: say one end within the zero, the other past the band, and a drift within the zero. That is a contradiction where the escalation width is at least twice the zero (K = 10 is ratified, but bands of a smaller K are built in tests, and maybe elsewhere) and where the two readings round alike. Try narrow bands, lines far from the origin, long runs, a direction that is not quite unit, all at the least ε. A pose that main answers and this calls a fault is a MAJOR.
6. **Conditioning.** The offset at an end is read at a point formed along the line from its stored origin; the old reader took the middle and half the drift. Where a line's origin is far from its run, which of the two loses more? (`work/germ/plane-line-reads-its-offset-at-a-point-formed-far-along-the-line.md` is about this and stays open. PR 10719, in review, has a better-conditioned height, which this PR takes over once that one is in. So what matters here is whether this PR makes it WORSE.)
7. **The rows can go red** for what their docs say, and the drawn row holds what it claims without a floor on what it drew. What does it not draw (a plane that is not `z = 0`, a run of another length, a line stored far away)?
8. **The two siblings** (`a-line-against-a-wall-and-a-spiric-…`) are read and not reproduced. If a draw of yours shows one in a few minutes, that is worth having; don't spend long on it.

**Weigh in the style lane:** Q1 (does anything else ask how a line's run sits against a plane in its own way? `within_band.rs`, the census, `one_record`; `Constant` and `RunOnPlane` are near each other in this very file), Q2 (docs longer than what they defend), Q4 (who still says that the drift is asked first), Q7 (an attempt enum with a match inside a match; `EdgeFacePose::AxisOffset` now asks two questions, one for a plane and one for the rest).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, at most 2 build jobs when memory is short, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading, your draws on this head and on the merge base, and the mutants of claim 7. The author and hosted CI run the suites; don't run them whole.
- Reds that main has too: say so by name, and go on.
- Push rows and probes worth keeping to `review/line-pose` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
