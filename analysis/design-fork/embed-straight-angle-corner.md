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

**Agreed after round two (on the final state):** order up first, the run as fallback on every chart, nothing new in tier 3, the sibling row a different question. Tokens in total so far: A 193,930; B 201,544; C 289,752 (first report 261,048).

**All three made the state conditional on the measurement** and named the same switch: if the run alone presents the corner on the cylinder's chart AND the pair certifies in both fillet orders, each moves to run-only with the order-up reading filed; if the run presents but the pair stays unsigned while the second-order numbers decide, the agreed state stands; if neither certifies, no state is chosen before the next refusal is traced. Reconciliation is held open for that result.

## Round three (dispatched 2026-12-06T19:46Z after the measurement; all in by 2026-12-06T19:46Z)

Each designer was resumed and shown the measurement lane's four messages verbatim (`-measurement.md`) and the other two's round-two reports, and asked five things (`/root/embed-design/round3-msg.txt`: the final state; the fallback's scope; the order of the two readings; the words for Ev in short sentences; the unit). Reports: `-A-r3.md`, `-B-r3.md`, `-C-r3.md`.

| label | moved? | round three |
|---|---|---|
| A | on scope only | Core as round two. "The run on every chart, the table gone" leaves this fork for EMBEDCHART's row (result 1: the run does not present the witness even with the table off; result 2b: the order-up reading alone certifies the pair). Read the two pins: the run's region is the face's in both (likely, not measured). Order-up first. A ten-sentence paragraph. |
| B | on scope only | Same. Withdraws its round-one clause (it named the sibling and gave a recourse). Order-up first: the line reading leaves the zero on the shared edge, so the partner's surface signs the pair. A nine-sentence paragraph; no recourse named. |
| C | on scope only | Same. Adds: result 1 is a limit for EMBEDCHART's row (the run admits no far end of the shared edge in its rectangle); the two pins are a pin problem, not a soundness problem; each of the three re-pinned rows needs a bend-away twin that stays the run. An eleven-sentence paragraph. |

**All three agree on the final state.** Order-up first at a straight-angle corner (the bend's sign over the piece at the vertex; the dip within ε); bend toward the face reads from the shared edge; bend away or undecided reads as one run where that reading exists, else unread; nothing new in tier 3; the run on curved charts is EMBEDCHART's row; the sibling row is a different question; words added to `[topology.tiers]`, for Ev.

Tokens in total: A 216,973; B 224,642; C 321,975.

**Closing round:** one assembled draft (`-draft-passage.md`) to all three, to sign or amend.

## Closing round (all in by 2026-12-06T19:52Z)

Each designer was resumed and shown the one assembled draft and four decisions beside it. Reports: `-A-closing.md`, `-B-closing.md`, `-C-closing.md`.

| label | signs? | amendments |
|---|---|---|
| A | yes, with two | The first sentence ("can also need reading one order up"); the dip bullet names the rate that is zero only to rounding; "its dip within ε" on the sentence that reads from the shared edge. Decision 4 should say a bend-away corner on a cylinder, a cone or a sphere stays unread until EMBEDCHART's row lands. Agrees with all four decisions. |
| B | yes, with two | "First" and "second" defined before use; the rate named, and the order-up reading entered where its enclosure at the vertex holds zero. The PR body could name the chart-curve kinds with no second-derivative enclosure. Agrees with all four decisions. |
| C | yes, with five | "First" and "second" defined; the bend as a second derivative (not "turns"); the dip without "wrong side"; no "convex corner" (the clause does not define one); the refusal names the two faces and what they share and promises no split. Decisions: 1 with "the rate is its enclosure at the vertex's own parameter, at its larger end"; 3 with "tried only where the first order leaves the piece at the vertex unsigned, so no corner decided at first order changes"; 4 with the kinds that have no bend enclosure and "the unit claims the pair, not the body". |

No amendment contradicts another, and none moves the final state. The orchestrator merged them into one passage (`-final-passage.md`, which says whose words each change is) and did not run a further round on the wording: agreement is judged on the final state (rule 4), and it has not moved since round three.

Tokens in total, as the harness reports them: A 219,925; B 227,746; C 335,617 (first reports A 175,803; B 181,312; C 261,048).


## Ev's question on the PR, and round ev1 (2026-12-06 20:45Z recorded)

Ev on PR 8624 (2026-12-06 20:25Z): "this is really specific. what are the underlying principles? does it generalize to cases other than the one you describe here?"

**Round ev1** (each given Ev's question and five asks, `-ev1-question.md`; answers `-{A,B,C}-ev1.md`). All three: one principle (a side of a separator, read at the order of contact: that order's derivative one sign over the piece, the lower orders' excursion one distance within eps); the tangent contact signed on PR 8533 and the corner are two cases of it; orders one and two read, three or more not; a chart curve's advance, a chart one-to-one and a face tangent to a separator away from what is shared are other questions. Apart on: the words; whether the 8533-signed sentences are recast (A, B) or kept word for word (C). Tokens at this round, as the harness reports them: A 239,238; B 255,294; C 119,523 (C's figure is lower than its earlier total 335,617; recorded as reported).

**Closing round ev1** (one assembled draft with six choices, `-ev1-draft.md`; reports `-{A,B,C}-ev1-closing.md`). All three signed with amendments. C moved on choice 2 (recast, on condition the PR body lists each signed sentence and where its content sits). C split on choice 6 (the draft's last paragraph, on a curve tangent to a chart axis's columns, out of the clause and into the PR body). Tokens: A 246,443; B 261,673; C 141,736.

**One further short round on the split** (A and B each shown C's argument on choice 6, and the two amendments that differed on one sentence, "tangent to both" against "tangent to that ray"). Both moved to C's on choice 6 (A: the narrowed scope sentence now marks where the principle stops; both: ratified text should not close half of an open row). Both took "tangent to that ray" (A: "tangent to both" is false at a tied vertex). Tokens after it: A 247,710; B 262,519; C not resumed (141,736).

**Agreed:** the passage in `-ev1-final-passage.md`. No split stands.
