# Draw: a-stored-frame-that-is-not-exactly-a-rotation

- Date: 2026-12-11 (drawn at 19:31Z, at dispatch).
- Protocol: `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 142, 46.
- First byte 142 is not below 86: two designers.
- Second byte 46 is even: **Opus is A, Fable is B.**
- Models as dispatched: A = Opus 5.5 (Agent tool, model `opus`), B = Fable 5.2 (Agent tool, model `fable`). The harness's report of each agent's model is recorded with its first report.
- Program: ONEROUND; the question is one of the re-posing census's (`work/oneround/site-rounding-charges-owed-a-re-posing.md`).
- Dispatched 19:32Z as background agents of the orchestrator's session, each with a private copy of `problem.md`: A = agent `a73b6cf01a16986ba`, B = agent `a5f8a2114955c078c`.
- A's first report delivered 19:38Z (saved as `round-1/A.md`; harness: 129,718 tokens, 24 tool uses), not read against B until B reports.
- B's first report delivered 19:45Z (saved as `round-1/B.md`; harness: 235,917 tokens, 51 tool uses, 672 s).

## First reports (recorded before anything else)

| | answer | one line of argument | confidence | rejected the framing | proposed changing ratified text |
|---|---|---|---|---|---|
| A | At `f64` a stored frame is read as its rotation (the polar factor), nothing measured or charged; the enclosure at `Interval` is the bound. `RigidMotion::rounding`, `Frame::rounding`, `frame_error`, `frame_defect`, the orthonormal twin and `Frame::square` go. Leans, unsure, to product mints always re-squaring. | Every mint stores axes within a few rounding units of a rotation, and rounding is accounted at one crossing only (f64 to Interval); the charge measures the axes against their own nearest rotation, which guards nothing the contract asks for. | likely | y (the two texts are not two rulings: the charge clause is agent text of PR 7323) | n (code docs only) |
| B | The same final state: at `f64` a frame is a rotation and nothing reads its distance from one; the measurement and the three terms on it are deleted; `Frame::square` and `SquareFrame::width` go; the oracle stays in test support. | The defect is rounding of the admission rule's own order (measured: at most 11u fresh, 22u over chains), same-size errors sit beside it uncharged, and the term over-charges the near extreme by about 400 times its own bound in a worked example. | likely (sure on provenance) | y (the same correction) | y (wording of `[scalars]`'s fork-274 sentence; the geom-brep README parenthesis) |

**Agreement:** the two recommend the same final state. No reconciliation round was run.

**Outcome:** not put to Ev as a fork. Both designers found, and the orchestrator verified (`git log --all -S'fork 274 decision 1' -- crates` gives `84e9dd4672`, PR 7323, which has no comment and no review and was not an `[ev]` PR), that the clause the question set against Ev's principle was never Ev's. Under protocol rule 1 a fork that does not go to Ev as an `[ev]` PR is not a row; this file is the record. B's proposed rewording of `[scalars]` is not taken (the deletion does not need it; A holds no ratified text changes); Ev is told of the outcome in passing.
