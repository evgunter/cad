You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE pull request, PR 11167, at the FROZEN HEAD that your prompt names. It is stacked on PR 11156, whose frozen head your prompt names too: **your diff is `git diff <head of 11156> <head of 11167>`.** PR 11156 has a reviewer of its own; report what you find in it, but don't review it.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** Where two solids' faces lie on one plane, a Boolean keeps one copy and drops the other. A dropped copy can overlap several kept faces, and has to be divided along the kept copy's edges, so that each piece can be glued or thrown away (`crates/topo/src/boolean/fate.rs`, `cut`). Each kept edge becomes a chord. A kept corner that lies where the dropped face has no vertex gets a lone vertex, a ring of one point, and each chord that ends there is drawn from it. When a chord divides the face, `rehome` says for each ring which of the two pieces it goes to. On main it asks the ring's vertices, and refuses where all of them lie on the new piece's boundary. This PR then asks the middles of the ring's own edges, and of the chords still owed at its vertices.

A second setting: the kernel certifies a document over a box of parameters. It runs once on numbers (a member, `f64`) and once on enclosures (`Sym<Interval>`), and a leaf certifies only where both leave the same record of decisions and the box leaves nothing undecided.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- `crates/topo/src/boolean/fate.rs`, whole, and what it calls: `point_in_face` and its walk, `place_ring`, the `mef`/`mekr` that `cut` uses, and both callers of `cut` (the section path and the containment fallback) up to where each turns `CutError` into a refusal or goes on.
- `climb_agreeing` in `crates/geom-core/src/ladder.rs`; `Indeterminate::in_band`; ERROR-DESIGN's E6.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11167 --jq .body`, `gh api repos/evgunter/cad/issues/11167/comments`), and the rows of `work/` in its diff.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **A middle decided strictly speaks for its whole edge.** The premise is that a chord, and an edge of a ring, never crosses the division. When can it: a kept edge that crosses an edge of the DROPPED face with no vertex recorded (within the band, or a reading that called it a touch); kept edges of two faces that overlap within the band; an arc whose middle is inside while its ends leave the face; an edge that runs along the division for part of its length; a closed edge? Is a ring put on the wrong piece loud later, and where? A silent wrong body is a MAJOR.
2. **The chords handed over are the chords that will be drawn.** `cut` settles every chord's ends before it draws the first. On main each chord's ends were read in turn, on the face as cut so far. Can an end's answer change by the cuts before it: a vertex that a `mef` moves to another face, a lone vertex that a `mekr` takes up, a face key that a piece takes over, two chords between one pair of vertices? What of a chord whose own end lies on the piece being divided off?
3. **Every middle asked must agree, and a disagreement is loud.** Two rings joined by an earlier chord, a vertex that several kept corners share, a ring with chords on both sides of the division: what is the answer, and is it the right refusal where a further cut could have settled it?
4. **Only a middle shown in band is passed over beside one that decides.** `diag.in_band()` at `Sym<Interval>`: can a box show "in band" where a member decides the other way? Can the box pass over a middle that a member reads, or read one that a member passes over, and the record still be alike (a silent certificate), or never alike (a leaf that no split settles)?
5. **`CutError::Open` is a refusal on the section path and a limit on the containment fallback.** On the fallback the face stays uncut and the Boolean goes on: over a box, is the open reading still on the record, so that no leaf certifies with a face uncut that a member cuts? At `f64`, does the uncut face build the same body as on main?
6. **Nothing that builds on PR 11156 refuses here, and no body differs.** The author drove 15,718 single operations, 1,803 chains of wedges, and 2,576 ball and tube operations, and before `Open` existed for the first of them. **Compare whole chains, not single operations redrawn**: an earlier operation's result, with the same shape and other keys, is where the last faults came from. Look where those draws don't: faces that are coplanar and overlap in several pieces, holes in the dropped copy or in the kept one, a lone vertex that three or more chords end at, curved coplanar edges (a disc's rim on a plate), stacked and rotated prints of one plate on another.
7. **The rows can fail**: by two or three mutants of your own that the body does not list (one that takes the first middle that decides without asking the rest; one that hands over the chords already drawn).

**Weigh in the style lane:** Q1 (`Owed`, `Run`, `CutError::{Open, …}`, and the readers of a ring's place in `chord_join.rs`: is one question asked in two places?), Q4, Q5, Q7 (is a lone vertex that waits for its chords the right representation at all, or would another order of the cuts need no question?).

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`, one build at a time. Prefer the foreground. Never end a turn with a run pending.
- What is enough: the reading; one randomized hunt over chains of Booleans with coplanar faces at `f64`, head of 11156 against head of 11167; unit poses for claims 1 to 4, some of them over a box; the mutants. Don't run whole suites. sweep's `all` test binary takes over 8 GB in rustc: leave it, and link a small example of your own. A generator you can start from: `crates/sweep/examples/review_join_order.rs` on `review/join-order` (`probe/review-11156/README.md` there says how it is run).
- Reds that main has too: say so by name, and go on (`escalation-question-marks` and `reader-door-catches` are red on main).
- Push rows and probes worth keeping to `review/fate-cut` (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
