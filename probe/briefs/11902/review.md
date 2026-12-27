You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11902, at the FROZEN HEAD that your prompt names. Your diff is `git diff $(git merge-base origin/main <head>) <head>`.

This is a FULL review: claims to falsify, and the style lane beside them. You are its only reviewer.

**The setting.** `census/face_pair.rs::parted_allowing` says whether two faces stand apart. It tries several tests, each a proof by itself. They were steps of one reading, so one that a range of dimensions left undecided stayed on the decision record though a later one showed the gap, and a record with an undecided reading certifies nothing. The PR makes them attempts at one question (`k_stats::read_in_turn`): the record then holds the pair's answer and nothing of the attempts before it. What can go wrong: an undecided reading that is dropped where some member of the range would have answered otherwise (a false certificate), an answer that a box and its members record differently (a certificate lost), or an answer that moves.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11902`, `.../issues/11902/comments`).
- `crates/topo/src/census/face_pair.rs` whole, `crates/topo/src/separating.rs`, `census/depth_gap.rs` and `census/in_plane.rs` (or where those modules stand), and every caller that the body's table names.
- `geom-core/src/k_stats.rs`: `read_in_turn` and its family with the four conditions in their docs, `answered`, `Unanswered`, `AttemptEnd`.
- `docs/DESIGN.md`: `[verdicts.apart]`, `[verdicts.bound]`; `docs/ERROR-DESIGN.md`: E6 and E12.

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **No answer moves.** For drawn pairs of faces, main's `parted_allowing` against this one, at `f64` and over boxes of several widths (1e-6 to a tenth of the size), on kinds and poses that the suites do not hold much of: only 108 of the author's 32,110 pairs were at `Interval`. All kinds of faces against each other, patches as well as whole walls, axes parallel, crossing, skew and a hair off each other, a gap below, in and above the band, and `allowed`/`pad` at the values that each caller hands in. Compare `Some(true)`, `Some(false)` and `None` apart. Copy main's function beside the new one, as the author did.
2. **What a box drops, no member would have answered otherwise.** For each box of the hunt, its whole record against that of its corners, middle and several random members: where the box has nothing open, every member's record is the same, name for name and sign for sign. Count the parts by which stage answered in the box and which in the member.
3. **What a box leaves open is something that a smaller box may settle.** Look for a pair that main certifies over a range and that now stays open, or is refused as final: the answer "not shown apart" is recorded now (`answered(.., Negative)`), where main recorded only the readings beneath it. A pair near touching, whose members are partly apart by a test and partly not shown.
4. **A direction left undecided is "not tried".** The stages `Normals` and `Aims` only propose. Is a proposal's undecided reading really gone where a later stage answers, and still there where none does? Can a direction be proposed at the box and not at a member (or the reverse) in a way that changes the pair's ANSWER, with nothing open?
5. **`None` means what it meant.** Main returned `None` where a face has no cover, where the aimed reading refused, and where the in-plane one did. Check `left` against main path by path, the early `return`s among them, and what each caller does with `None` against `Some(false)`.
6. **Every caller holds the new record.** The table names eight. One attempt of an outer question that itself runs a question: is the inner answer dropped with its attempt where it should be, and kept where the outer one stands on it? Does any reader, test, pin or doc anywhere still name an entry that is no longer written (`DepthGapRead::Toward`, `Across`, a direction's own verdict)? Search every crate, slow rows and tours too.
7. **The document.** Drive the sliding pin yourself with an assembly's check asked for (the author's branch `boxfinish/delete-sweep-leaf-switch` asks it; the row says how it is reached without that), with other offsets, with the axis moving along the other direction, tilted by a small angle, and with a pin that touches the hole at one end of the range. The last must never certify.
8. **The rows can fail**: three mutants of your own, one that keeps an attempt's undecided reading, one that drops all of them though nothing answered, one in `left`.
9. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile it, tests too, and run the changed files' rows there.

Price: the pair reading on the heaviest wall of `sweep`'s corpus, main against head, order swapped.

**Weigh in the style lane:** Q1 (does another function still try the same tests as steps of one reading? `one_carrier`, the same-side interiors, `draft`), Q2, Q7 (stages that hand their finds on through captured variables: `dirs`, `reads`, `proposed`, `along`, `within`; can a stage read what an earlier one did not write?), Q8.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending.
- What is enough: topo's unit tests for the reader (put your own rows beside `face_parted_rows.rs`), a small crate of your own outside the workspace that uses the public API of sweep and editor-core for the documents, and nothing whole. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary whole; copy the rows' file into your own crate. Don't run whole suites.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
