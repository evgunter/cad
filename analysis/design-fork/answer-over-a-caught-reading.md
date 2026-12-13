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
