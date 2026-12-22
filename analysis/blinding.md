# Design fork: first-round-priced (is a face's first round admitted against a budget?)

Dispatched 2026-12-22 by the SECTARMS orchestrator, each designer in its own cloud session. Arm byte 165 (≥ 86): two designers. Blinding byte 58 (parity 0): Opus is A, Fable is B.
Protocol at dispatch: e4f7f90fbdb
Deviations: none at dispatch.

First reports (2026-12-22, main cef6ddf28, delivered separately, neither shown the other): both say a first round is a reading, never admitted against or refused on a budget; both delete `TRIM_IMAGE_SPANS` with nothing in its place; both have the kernel's constant pay only for refinement past the reading, in `[tolerance.measure]`.

- A also moves the cost: the trimmed lane stops cutting an image at its own knots, the sliver factor becomes ⌈R/2⌉ over runs of control steps, so a reading's cost does not depend on how finely an image was fitted. Keeping a face's reading between questions is the same principle but a separate build. Confidence: likely.
- B keeps the lane's cuts and puts "a surface already read is not read again for a later question" into the ratified text as part of the same answer. Names the image's degree as a separate design question. Confidence: likely.

Agree on the question asked: yes. Differ on: the knot cuts (B did not consider dropping them) and whether held readings belong in this answer's text.
