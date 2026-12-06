# Design fork: what the embedding certificate reads at a corner of one face whose two edges meet at a straight angle

Program EMBED. Protocol `d327ffb520` (`docs/DESIGN-FORK-PROTOCOL.md`).
Item: `work/embed/a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided.md` (with `work/embed/a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell.md`).

## Draw

Drawn 2026-12-06T18:25Z, two `/dev/urandom` bytes (`od -An -N2 -tu1 /dev/urandom`): **61, 176**.

- First byte 61: below 86, so **three designers**.
- Second byte 176: not 255; 176 mod 3 = 2, so **Fable is C**; the two Opus designers are A and B.

Designers: three fresh agents, none resumed, dispatched concurrently with one identical statement (`embed-straight-angle-corner-statement.md`, beside this file). Exact versions to be confirmed from each agent's transcript after its report.

## First reports (recorded 2026-12-06T18:40Z, before any reconciliation)

Each designer worked alone; none saw another's report. Verbatim reports beside this file (`-A-first.md`, `-B-first.md`, `-C-first.md`). Versions read from each agent's transcript.

| label | model (transcript) | tokens | tool uses | wall | recommendation |
|---|---|---|---|---|---|
| A | claude-opus-5-5 | 175,803 | 32 | 344 s | The two edges read as ONE RUN through the vertex (`present_corner`'s run reading; signs only). Delete `reading_in`'s `Reflex` table. No text change. Sibling row is not the same question. Unsure the witness then certifies. |
| B | claude-opus-5-5 | 181,312 | 20 | 454 s | Read ONE ORDER UP wherever a one-face first-order reading vanishes at a vertex: sign of the second derivative over the piece (mean-value form) plus a conceded depth within ε. New second-derivative enclosure on the chart curve. No tier 3 fact. Sibling row IS the same reading. Optional clause in DESIGN. |
| C | claude-fable-5-2 | 261,048 | 41 | 805 s | One order up (sign of the bend over the piece at the vertex, dip ≤ rate² ÷ (2 × least bend) within ε) WITH the one-run reading as fallback where the bend is away from the face or undecided. No tier 3 fact. Sibling row is not the same question. Two sentences added to DESIGN. Unsure the witness then certifies. |

Disagreements entering round two: (1) run reading alone (A) against second order (B) against second order with the run as fallback (C); (2) whether the sibling row is the same question (B yes; A, C no); (3) whether ratified text needs added words (A no; B optional; C yes); (4) a fact none ran: whether the run reading presents this corner on a cylinder's chart and whether the witness then certifies (a measurement lane, `embed/corner-run-probe`, is settling it).

## Round two (dispatched 2026-12-06T18:41Z; all in by 2026-12-06T18:44Z)

Each designer was resumed and shown the other two's first reports (files beside this one), the four points of difference, and that the measurement lane's result was not yet in. Reports: `-A-r2.md`, `-B-r2.md`, `-C-r2.md`.

| label | moved? | final state after round two | what moved it / what it holds |
|---|---|---|---|
| A | yes | Order up first (sign of the bend over the piece at the vertex; dip within ε); the run as fallback on every chart; the surface-kind table goes; no tier 3 fact. | The run's zero follows the next edge, so the partner's carrier cannot be the separator (checked: `past_read`, `through_read` "never in the carrier arm"); only a graph separator signs it. One sentence of DESIGN, optional for soundness. |
| B | yes | Same as A's round-two state. | The convex fillet: an edge bending away from the face makes the line reading false at every order, so order-up alone refuses valid rounded outlines on curved charts (PR 7320's recorded reason). Sibling row not the same question (changed). Words advised. |
| C | no (one refinement) | Same state; adds: the rate at the vertex's own parameter is read first as a sign at a point, and the order-up reading is tried only where it contains zero. | Holds the two sentences if the order-up reading is built; none if the state ends run-only. |

**Agreed after round two (on the final state):** order up first, the run as fallback on every chart, nothing new in tier 3, the sibling row a different question. Tokens in total so far: A 193,930; B 201,544; C (first report 261,048; round-two total to be read from the harness).

**All three made the state conditional on the measurement** and named the same switch: if the run alone presents the corner on the cylinder's chart AND the pair certifies in both fillet orders, each moves to run-only with the order-up reading filed; if the run presents but the pair stays unsigned while the second-order numbers decide, the agreed state stands; if neither certifies, no state is chosen before the next refusal is traced. Reconciliation is held open for that result.
