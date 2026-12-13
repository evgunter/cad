# Design fork: an attempt that answers over a reading its own walk caught (E6)

- Row: `work/boxfinish/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md` (`design: true`; the question is its last section, written by the reader door's lane on PR 8457's branch).
- Protocol: `01b2fbcb3f4`.
- Drawn 2026-12-13T01:47Z, two `/dev/urandom` bytes: **253, 97**.
  - First byte 253 (not below 86) → two designers.
  - Second byte 97 (odd) → Fable is **A**, Opus is **B**.
- Brief: `probe/briefs/designer-answer-over-a-caught-reading.md` @ `fe144c37ca4` on `boxfinish/briefs`, the same for both, the problem only.
- Dispatched 2026-12-13T01:47Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWXaZhr2C6wR6nbdEST`, configured `claude-fable-5-2`, created 01:47:35Z.
  - **B**: `session_013QoYWUd4hBVX1exHgZDJ93`, configured `claude-opus-5-5`, created 01:47:37Z. **Its start was refused for a session limit** (the account's, not the model's: not rule 8's case). Four finished lanes were archived and one message asking it to start went at 01:48Z, and a second at 01:56Z after three more were archived; its prompt is kept. So the two were dispatched together but B starts later than A; neither sees the other's report until both are in.
- B's session started 2026-12-13T01:55:57Z (`get_session` at 01:59Z: running, last served `claude-opus-5-5`), eight minutes after A's.

## First reports (recorded before any reconciliation)

- **A**, 2026-12-13T01:55:29Z (8 min after dispatch). `round-1/A.md` (committed once B's was in).
  - Answer: leave E6's sentence and make it true by changing how the walks ask. The readings an answering walk passes are three things, none a question that ended unanswered: (1) the band is the reading (a ray within the band of an edge meets it; Zero and sliver are the same answer "within", asked through a three-valued classifier); (2) a one-sided test inside a search, where "not proved" takes the general reading; (3) a refusal placed on the ray as a mark the count never reaches. Each is asked through a door whose outcome type is the walk's own question, so an answering attempt holds no escalation by construction and the door's check becomes `unreachable!`. Keeping them (the head) is the safe interim.
  - One line of argument: an escalation is written when the classifier returns undecided, before the code that asked has said what that outcome is to it; it should be written when a question ends unanswered.
  - Confidence: likely. Rejected the framing: yes (three phenomena with one cause, not one class; and a kept terminal escalation refuses a leaf for good, it does not bisect). Ratified text: yes, E6's condition 1 ("an attempt answers only from signs definite over the leaf" → "every reading an attempt's answer rests on holds at every member of the leaf"); it reports the conditions as agent-written, added in `f4eac1033b`.
  - Measurements it asks for (need a build): the tilted cut's kept escalations by kind; a needle fixture for its claim that a leaf whose answering ray meets an edge in band at every member is refused `SliverTerminal`. Both sent to the reader door's implementer at 02:00Z as measurements, with no designer's answer attached.
- **B**, 2026-12-13T02:03:06Z (7 min after its start, 15 after dispatch), `round-1/B.md`.
  - Answer: keep E6's sentence; the walks are wrong, not the rule. Three classes, none a question the answer depends on: (A) an instrument whose in-band outcome is its answer (the ray's reach; a reach door in `k_stats` that records a verdict, Within / Past, and escalates only on a straddle of Kε); (B) a sufficient reading superseded inside the same attempt (through `read_in_turn` or `k_stats::splice_superseded`); (C) a reading the answer never reached (read the vertex mark only when the count reaches it). Then the reader door fails loudly, as a kernel defect like `Parted`, on an answering attempt whose frame holds an escalation. The head's behaviour is the interim, under an open P1 row.
  - One line of argument: the escalation channel has two meanings that disagree (the classifier writes "this margin came out in band", E6 reads "this node's question ended unanswered"); each site states why an undecided reading does not stand.
  - Confidence: likely. Rejected the framing: yes (three classes, not one phenomenon). Ratified text: yes, by addition: one sentence on E6 (a frame holds only readings its answer rests on, so an answer over an escalation is a kernel defect) and one clause on `[verdicts]` (within the band of an edge is a reading of the ray's reach); it calls E6's two conditions right.
  - One site it could not clear: `curved_edges::fold`, where a spread straddling Kε is read as one meeting.
- **Agreement on the final state: yes in substance.** Both: E6's sentence stays and is made true at the walks; three kinds with one cause; each asked as what it is; then the door treats an answering attempt over an escalation as a kernel defect; the head's keep-and-bisect is the interim; both predict `SliverTerminal` on a kept terminal in-band escalation. They differ on: what the second and third kinds leave on the record (nothing, against a superseded or detached reading); the ratified text (re-word E6's first condition, against add a sentence to E6 and a clause to `[verdicts]`); whether `fold` is sound; whether "loud" is `unreachable!` or a typed defect.

## Round 2

- Dispatched 2026-12-13T02:05Z to both, the same message but for which file is "yours": `probe/briefs/fork-caught/round-2.md` @ `46e743d19c4` on `boxfinish/briefs`, with both first reports beside it (labels only). Six points put to both; the measurements (the tilted cut's kept escalations by kind; the needle fixture) are with the reader door's implementer.
- Replies: **B** 2026-12-13T02:06:42Z, **A** 02:07:36Z (`round-2/A.md`, `round-2/B.md`). Agreed after the round: kind 1 is a reach reading (past / within / unplaced; only a straddle of Kε is undecided); kind 2 records nothing (B withdrew the superseded splice: it keeps the route's verdicts on the record outside the reader door, which is the `Parted` defect); `curved_edges::fold` is not sound by reading and becomes a kind-1 reading of the spread (A withdrew its classing as one-sided); the door's check becomes `unreachable!` once the sites close; neither waits on the measurements; PR 9088 does not bear.
  - **Crossed** (each took the other's first position): kind 3 (A now reads the vertex on demand; B now carries the margin as a value and logs nothing where it is read), and the ratified text (A now keeps condition 1 as written, adds B's first `[verdicts]` clause and a re-worded E6 sentence; B now leaves `[verdicts]` alone and re-words condition 1's "each held by the reader's door").
  - A adds: `edge_gap::shown` needs its own sentence (in-band is "not shown"); `edge_meets`' span reading is kind 2 where the far bound overtakes and kind 3 where a graze is marked; a P2 defect to file on `fold` whatever is decided.

## Round 3

- Dispatched 2026-12-13T02:12Z to both, the same message but for which file is "yours": `probe/briefs/fork-caught/round-3.md` @ `02a1294d5c7` on `boxfinish/briefs`, with both second reports beside it. Four points: kind 3's two forms (same record or not, settled against the tree); one ratified text; `edge_gap::shown` and `edge_meets`; what gates the panic. Told to move on an argument or a fact only, and to write `For Ev` whole.
- Replies: **A** 2026-12-13T02:12:44Z, **B** 02:13:04Z (`round-3/A.md`, `round-3/B.md`). **Agreed on the whole final state.** What moved: B moved to reading on demand for kind 3 (a fact: `vertex` logs a verdict through `decide_magnitude` wherever it decides, and the same walk runs outside the reader door in `solid_contain::cast_ray`, so reading up front leaves a decided reading of an unvisited vertex on the record); B moved to `[verdicts]` gaining a sentence (its ray sentence says what a ray reads, not that the reading is decided over a box). On E6's "each held by the reader's door" the two crossed a second time: A now re-words it (the readings hold condition 1, the door checks it), B now keeps it (it reads "held" as "enforced") and inserts one sentence after it. The gate for the panic: both name the census file's `nested` lines and a suite run of the check, in slightly different words. `edge_gap::shown`: A calls it a band reading cut at ε; B leaves it to the unit, by reading its consumer.

## Round 4

- Dispatched 2026-12-13T02:20Z to both, the same message but for which file is "yours": `probe/briefs/fork-caught/round-4.md` @ `b2ebb379dd6` on `boxfinish/briefs`, with both third reports beside it. Wording only: E6's "each held by the reader's door" (the orchestrator's reading put to both: they agree on the facts and read "held" in two senses, so the phrase is what to fix), one wording of the `[verdicts]` sentence, and whether the two gates are one. Told not to swap again; ≤ 40 lines.
- Replies: **A** 2026-12-13T02:21Z, **B** 02:21Z (`round-4/A.md`, `round-4/B.md`). **No position on the design moved; the wording met.** E6: B accepted A's text as it stands (the readings hold the first condition and the door checks it; the door's signature holds the second). `[verdicts]`: each took the other's wording (A signed B's with "refused" changed to "undecided"; B withdrew its own for A's, which does not name Kε). The gate: one, the census holding no `nested` line and the whole workspace suite, slow set included, at the three ε, with no answering attempt holding an escalation; the counter build is the builder's tool.

## Last exchange

- Sent 2026-12-13T02:25Z to both, one question: which ONE `[verdicts]` sentence goes to Ev, since each had taken the other's.
- Replies (`last/A.md`, `last/B.md`, both 02:26Z): **both sign either.** A puts first its own wording with B's optional tail ("…at a point value and at every member of a box alike; a distance that straddles the band's edge decides nothing, and the ray is set aside"); B puts first A's round-4 sentence ("…decided where the distance lies below Kε at every member and undecided only where it straddles Kε"). The orchestrator put the shorter (B's first) in the diff and the other in the PR body as the alternative; the choice is Ev's.

## To Ev

- `[ev]` PR **9097**, opened 2026-12-13T02:32Z, branch `boxfinish/ev-an-answering-attempt-holds-no-escalation`: the E6 sentence, the `[verdicts]` sentence, the row's recommendation half (labels only), four parked unit rows and the `fold` defect row. Both round-3 `For Ev` sections in the body, labelled A and B.
- Reconciliation ended in agreement after four rounds and one last exchange. Neither recommendation waits on the two measurements (with the reader door's implementer, not yet in).

## Designers' figures (`get_session`, 2026-12-13T02:33Z, both idle)

| label | session | configured | last served | output | cache read | cache write | input | cost |
|---|---|---|---|---|---|---|---|---|
| A | `session_013QoYWXaZhr2C6wR6nbdEST` | `claude-fable-5-2` | `claude-fable-5-2` | 65,787 | 8,023,323 | 177,451 | 628 | $7.08 |
| B | `session_013QoYWUd4hBVX1exHgZDJ93` | `claude-opus-5-5` | `claude-opus-5-5` | 62,498 | 8,100,810 | 156,814 | 640 | $4.13 |

Mapping for the row's second commit: **A = Fable 5.2, B = Opus 5.5** (bytes 253, 97).

## The two measurements (in 2026-12-13T02:48Z, from the reader door's implementer)

- Tilted cut, ±0.025 and ±0.05, on `546ce4252a6` (escalations do not read the role, so `653fe28eb39` reads the same): every kept escalation beside an answering attempt is kind (b), a reading the answer never uses, four per answer from one edge the ray passes, all straddling, none terminal. Dropping them certifies at width 0.025 (2 and 4 leaves against 4 and 8).
- Needle: not reached. Both fixtures stop before a side read over a box (the profile's `chord_side` bisects to the leaf budget; the other's witness does not build). Both designers' prediction (`SliverTerminal` on a kept terminal in-band escalation) is untested; no measurement contradicts either report, so nothing is handed back to them. Recorded on the unit rows on PR 9097's branch.
