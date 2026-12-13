# Design fork: what ends a routed walk on a body whose faces cross beside a shared edge

Program EMBED. Protocol `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
Item: `work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md`, with `work/embed/a-crossing-between-faces-that-share-an-edge-is-refused-without-a-witness.md`, both on `embed/wedge-clears` (PR 8359, head `b014f389d8`).

## Draw

Drawn 2026-12-13T11:23Z: two `/dev/urandom` bytes (`od -An -N2 -tu1 /dev/urandom`), **73, 139**.
- First byte 73 is below 86, so **three designers**.
- Second byte 139 is not 255. 139 mod 3 = 1, so **Fable is B**, and the two Opus designers are A and C.

All three are fresh cloud sessions with no context of earlier forks. They get one identical statement: `embed/w3-briefs` `briefs/design-routed-crossing.md` at `fa237002ce`, dispatched concurrently. Exact versions are read from each session at its report.
- Dispatched 2026-12-13T11:24Z, concurrently:
  - A `session_018u3gVFyHAvEdohFkjhyNb5`, configured `claude-opus-5-5`;
  - B `session_018u3gVKZMd8PQoGq8vBw8cm`, configured `claude-fable-5-2`;
  - C `session_018u3gVHKEkomGZhmbrvGjbY`, configured `claude-opus-5-5`.

  Each gets the same prompt text, pointing to the brief at `fa237002ce`.
- 2026-12-13T11:26Z: one addendum, sent identically to A, B and C at priority "now": the wedge lane's measurement of the mitre row as a fourth crossing row of the class (707 s to `Budget{Pairs}` against a 9.85 s pin of `Uncertified{.., Departure}`).

## First reports (recorded as each arrives, before any reconciliation)

- **C** delivered 2026-12-13T11:31Z (7 min from dispatch; it read the code and built nothing). Verbatim: `embed-routed-crossing-C-first.md`. Served model (`get_session` `last_served_model`): `claude-opus-5-5` (Opus 5.5). Tokens, read after its turn ended: input 54, output 31,170, cache read 3,628,513, cache write 110,387, cost USD 2.23.
  - Answer: the certificate gains a fifth outcome, `Crosses { witness }`, shown by sides. Two points of one face's cell are decided more than the band from the other's carrier, on opposite sides of it, and the carrier's zero set between them is decided inside both trims. No stop is needed. The pair budget stays as the backstop for crossings shallower than the band. It would also build PR 8452's part asks (near-run), which convict a subset before the walk.
  - Argument: every stop is a count standing in for an outcome that does not exist, so the defect is the missing outcome.
  - Confidence: likely (premise sure; soundness on free-form unsure; cost not measured).
  - Rejected the framing: y (not "which stop").
  - Proposed changing ratified text: y (adds a sentence to `[topology.tiers]` beside "a distance only clears", and the certificate paragraph's dual).
