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
