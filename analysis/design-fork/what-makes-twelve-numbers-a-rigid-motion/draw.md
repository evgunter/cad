# Draw: what-makes-twelve-numbers-a-rigid-motion

- Date: 2026-12-11 (drawn at 20:26Z, at dispatch).
- Protocol: `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 2, 209.
- First byte 2 is below 86: three designers.
- Second byte 209 is not 255; 209 mod 3 = 2: **Fable is C; the two Opus designers are A and B.**
- Models as dispatched: A = Opus 5.5 (Agent tool, model `opus`), B = Opus 5.5 (Agent tool, model `opus`), C = Fable 5.2 (Agent tool, model `fable`). The harness's report of each agent's model is recorded with its first report.
- Program: ONEROUND; the question is one of the re-posing census's (Q7; `work/oneround/site-rounding-charges-owed-a-re-posing.md`).
- Dispatched 20:33Z as background agents of the orchestrator's session, each with a private copy of `problem.md`: A = agent `a2daf820e995f3cbf`, B = agent `a811ad741f193f387`, C = agent `a1b8cc329b28c9d20`.
- Correction: the dispatch time above was written from memory and is wrong. The clock read 20:28Z just after the dispatch was recorded; the agents were launched within the five minutes before that.
- A's first report delivered by 20:32Z (saved as `round-1/A.md`, not read against the others until all are in; harness: 158,931 tokens, 28 tool uses, 268 s).
- B's first report delivered by 20:36Z (saved as `round-1/B.md`, not read against the others until all are in; harness: 201,549 tokens, 47 tool uses, 578 s).

## First reports (recorded 2026-12-11 20:49Z, before any reconciliation)

C delivered by 2026-12-11 20:49Z (`round-1/C.md`; harness: 303,349 tokens, 67 tool uses, 1,325 s). A's first report: 158,931 tokens; B's: 201,549.

Each row: answer; one line of argument; confidence; whether it rejected the framing; whether it proposed changing ratified text.

- **A.** Store a rotation as an unnormalised quaternion (four numbers, any nonzero one exactly one rotation); products are the quaternion product and nothing is measured, squared or poisoned. Defensible second: keep the columns and square every product at a point scalar unconditionally. Under either, the door from outside numbers decides the margins against the run's band levered by the session box, refuses a non-positive determinant, and stores the minted rotation, never the twelve numbers. Argument: nine floats cannot satisfy six equations, so the representation is what makes "is this a rotation" a rounding question. Confidence: likely (quaternion over columns: likely on semantics, unsure on `Interval` width and cost). Rejected the framing: yes. Ratified text: ASSEMBLY A6 and `placement.rs`'s general linear part.
- **B.** No door turns twelve numbers into a rigid motion: every motion is made by a construction (axis and angle; origin, axis and reference as STEP's `build_axes`; the aim and turn mints); a mint that multiplies motions re-squares its product every time by one polar step, with no measuring; at `Interval` the product is kept. A door re-posed at the band levered by the box refuses honest rotations at the least admitted ε. Argument: the door has two production callers and neither needs it, so the bad state can be unrepresentable instead of refused. Confidence: likely. Rejected the framing: yes. Ratified text: ASSEMBLY A6.
- **C.** Twelve numbers name the rotation nearest their linear part. The door becomes a mint that stores that rotation and decides the input's stretch over the session box at the input band (K·ε), refusing a mirror by the determinant's sign; a product at a point scalar stores the rotation nearest it, unconditionally, except arms exact by form; STEP always builds by `build_axes`. The quaternion was considered and dropped (it loses "w is the caller's axis bit for bit" and the symbolic lanes' node-for-node expressions). Defensible second for products: keep the bare product. Argument: the question with an answer at `f64` is which rotation the numbers name and whether reading them so moves anything; at K·ε honest matrices pass in every admitted run by the admission rule. Confidence: likely. Rejected the framing: yes. Ratified text: ASSEMBLY A6's sentence.

**Agreement on the final state:** all three delete `check_rigid`'s charged test and `measured_frame`'s keep / square / poison decision, have STEP mint by `build_axes`, and hold `check_rigid`'s contract and `measured_frame` to be agent text. B and C agree products are re-minted unconditionally by the polar step at a point scalar (A's second choice squares them; its first stores a quaternion). They differ on (1) the representation (a quaternion, or columns); (2) whether any door from outside numbers exists (none; one at ε levered by the box; one at K·ε); (3) what the re-mint is and whether exact arms are kept by form. Not agreed; round 2 runs.

## Round 2 (dispatched by 20:50Z)

All three resumed with the same message but for the label and the paths: private copies of the other two first reports, whole; where the three meet; five differences (what is stored; whether any door takes twelve numbers; what a product does while columns are kept; STEP's re-mint report; ASSEMBLY A6 and who holds a matrix from outside); the ask (what moved, whether its own argument is answered, a whole final state on all five); leave to measure on the crate through the build slot.
