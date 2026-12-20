# Draw: where-an-edge-first-leaves-the-band

- Date: 2026-12-20 (drawn at 02:48Z, at dispatch).
- Protocol: `9269d104df` (`docs/DESIGN-FORK-PROTOCOL.md`, last touched on main).
- Bytes (`/dev/urandom`, in order): 167, 129.
- First byte 167 is not below 86: two designers.
- Second byte 129 is odd: **Fable is A, Opus is B.**
- Models as dispatched: A = Fable 5.2 (Agent tool, model `fable`), B = Opus 5.5 (Agent tool, model `opus`).
- Program: EMBED. The unit `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band` (P1) stopped on its measure-first item 2 (lane session `session_018u3gVHLGmVCQ6p8Y1P8inq`, 2026-12-20 02:46Z). The problem statement is `problem.md`. The lane's candidate readings are withheld from the designers, per the protocol.
- Dispatched by 02:5xZ as background agents of the orchestrator's session, each with a private copy of `problem.md`.
- A's first report delivered by 03:0xZ (`round-1/A.md`; harness: 148,699 tokens, 16 tool uses, 444 s; nothing run).
- B's first report delivered by 03:1xZ (`round-1/B.md`; harness: 196,288 tokens, 24 tool uses, 879 s; nothing run).

## First reports (recorded 2026-12-20, before any reconciliation)

Each: answer; one line of argument; confidence; whether it rejected the framing; whether it proposed changing ratified text.

- **A.**
  - *Answer:* stop asking where the edge leaves the band. Read the edge as a head from each shared end and a rest. Every point of a head is within the band decided within ε (today's means: its greatest distance at most K·ε + ε, bounded from above by points decided on the face). The rest is more than the band, asked as a part is. An edge with no rest refuses. Nothing locates the cut.
  - *Argument:* a threshold crossing is certified between two levels, and the model's precision (`[tolerance.measure]`, ε) is the least gap. Every body valid under the clause has such a cut, and every body certified this way is valid after a displacement of at most ε. The clause already concedes "within ε … beside what the cells share".
  - *Confidence:* likely; cost unsure.
  - *Rejected the framing:* yes ("where it first leaves" is a level set no enclosure decides, and is not a fact of the body).
  - *Ratified text:* replaces the second distance's bullet, and adds a line on the head's reading to "How those distances are read".
- **B.**
  - *Answer:* keep the clause's meaning, and read the leave by a sign. From each shared end the reading goes within the band (upper bound), then rising over a piece holding the leave (a sign: tangent against the face's normals, or against directions from its boundary), then past (lower bound). No reading is decided at the band.
  - *Refuses:* a return into the band, an edge that never leaves, and an edge whose distance stands still or peaks exactly at the band. The last is an in-band refusal.
  - *Argument:* bounds alone can never certify the piece holding the leave, so shape information (a sign) is needed. A sign keeps the verdict a fact of the faces, with no new threshold.
  - *Confidence:* likely; the sign's means and cost unsure.
  - *Rejected the framing:* in part. As written, "a rest is asked its least distance" refuses every such edge (the infimum at the leave is the band), so the fault is that one sentence.
  - *Ratified text:* re-words the second distance; narrows "nothing asks where on the face the least is attained"; adds a paragraph on reading the leave by a sign.
  - *Rejects* two-level hysteresis: a threshold above the band is a third dial beside ε and K, and must sit well above ε.

**Agreement on the final state.** Both agree on:
- the premise: no bound reading decides the piece holding the leave;
- that the edge is within the band beside its shared ends and nowhere else;
- the refusal of returns and of an edge that never leaves;
- a new reading of every point of a piece within the band, from above;
- not asking a length.

They differ on (1) how the hand-over between head and rest is certified: two levels ε apart (A), or a rising sign over a piece (B); and (2) what follows from it:
- A certifies a sub-ε wobble above the band that B refuses;
- B refuses a stationary or peaked distance exactly at the band, which A certifies when it is within ε;
- B adds a shape reading (normals or boundary directions) that A avoids;
- B judges A's ε gap a new dial, while A takes ε as the model's own precision.

Not agreed; round 2 runs.

## Round 2 (dispatched by 03:2xZ)

Both designers were resumed with the same message but for the label and the path. Each got a private copy of the other's first report, whole, plus where the two meet and six differences:
1. how the hand-over is certified;
2. what each certifies that the other refuses;
3. whether ε is the model's precision or a new dial;
4. whether a sign is feasible and what it costs;
5. the premise that the literal text refuses every such edge;
6. the DESIGN text.

The ask: what moved, whether its own argument is answered, a whole final state with text, and, if still apart, the split as a decision. Measurement on the crate is allowed, read only.
