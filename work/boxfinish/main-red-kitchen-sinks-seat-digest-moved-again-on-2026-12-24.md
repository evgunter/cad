---
id: main-red-kitchen-sinks-seat-digest-moved-again-on-2026-12-24
kind: issue
title: Main red: kitchen_sink's seat digest moved again on 2026-12-24
status: open
opened: 2026-12-24
priority: P1
cost: S
---

Found by ONECOPY on PR 10358's branch, at every ε. `the_sweep_documents_evaluate_to_their_committed_digests` (`seat7_sweep_lowering.rs`) and `the_split_documents_evaluate_to_their_committed_digests` (`seat8_split_lowering.rs`) both read

`kitchen_sink: 0x89ae09e093aaea85 (want 0x839c73b96345e555)`

**Range.** Both pass at the default ε with main at `d2f6c0e86f` merged in, and fail with main at `12a0308dc3`. The branch's own difference is in tests, docs and the STEP printer, none of which the digest reads.

**Where to look, a guess.** PR 10346 is in that range and changes how the edge certificate asks for a line on a plane, so a stored residual or witness could move. No run separates it from the other nine PRs of the range.

**Owed.** Say which PR moved it, what changed in the body and whether the new body is right, then re-cut both constants. The pin was unjudged already, on `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md` and `work/formwords/kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged.md`.
