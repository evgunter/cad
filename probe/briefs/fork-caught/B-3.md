## For Ev

**Recommendation (likely).** E6's reader sentence stays as ratified: "an attempt, abandoned or answering, leaves no step and no escalation on the node". We make it true where it is currently false, which is in the ray walks, not in the door.

Each reading that a walk today "answers past" while it is undecided gets asked as the question it really is. Once that is done, an answering attempt holds no escalation, and the door panics if one ever does. PR 8457's head (keep those escalations, so the leaf bisects or is refused) is the interim. Both designers agree on everything below. What is left for you is four small rulings, listed at the end.

**Terms.**
- **Leaf**: a box of parameter values the document is replayed over. A **member** is one value in it.
- **Band**: a length below ε is Zero; above Kε it is definite; between the two is the *sliver* (K = 10).
- **Escalation**: the log entry written when a margin is not definite. The driver bisects on it. Where the enclosure lies wholly in the sliver (*terminal*), the driver refuses the leaf for good (`SliverTerminal`).
- **Verdict**: a logged decided reading. The **record** is a node's verdicts and escalations, compared against the nominal build's.
- **Walk**: one ray's reading of a body. An **attempt** is one walk tried by a reader that may try several. Its **frame** is what the attempt logged. The **count** is the running crossing count along the ray; the side is the sign of its first nonzero value.

**What the issue is evidence of (likely).** The classifier logs "a question ended unanswered" at the moment a margin comes back undecided. That happens before the code that asked has said what that outcome means to it. The walks' caught readings are of three kinds, and none of them is a question that ended unanswered.

1. **The band is the answer.** DESIGN `[verdicts]` poses the ray so that no tie-break arises: "a ray within the band of an edge meets the edge, half a crossing for each face the edge bounds". The half crossing is a fact about the ray, not a pick. If the ray really crosses one face, ½ + ½ is that face's one crossing. If it grazes a fold, ½ − ½ is the zero crossings.
   - **Becomes** a *reach* reading with two verdicts. *Within* where the distance lies below Kε at every member (Zero, sliver, or straddling ε). *Past* where it lies above Kε at every member. Only a straddle of Kε is undecided, and it sets the ray aside.
   - **Sites:** the edge gap (`edge_gap::Reach`) and `curved_edges::fold`'s spread of an edge's passages.
2. **A one-sided test inside a search.** "Is this piece proved clear?" Proved prunes the piece. Anything else halves it, or takes the general reading, which holds whichever way the test would have gone.
   - **Becomes** a door that answers proved / not proved and records nothing. This is `[verdicts.consumers]`' lane choice: "A lane choice records nothing".
   - **Sites:** `on_carrier::walk_kept`; `curved_edges::passes`; `line_patch::within` and `row_parity`; `spline_face::isolate`; the count's crossing order; `edge_meets`' span reading where its far bound overtakes the near one.
3. **A reading of a part of the ray the count never reaches** (a vertex, an edge's end).
   - **Becomes** a reading taken only when the count reaches it.

**Why "record nothing" and "read on demand", over the alternatives (likely).**
- **Kind 2.** Keeping the test's verdicts and dropping only its escalation (`k_stats::splice_superseded`) puts the search's route on the record. A box halves a piece that the nominal value proves clear whole, so the box's record and the witness's differ in length with no decision turned. That is the `Parted` defect PR 7700 set out to remove. Inside the side reader the door drops the verdicts anyway, but the same searches serve Booleans and sections outside it.
- **Kind 3.** Reading eagerly and carrying the undecided margin as a value does not give the same record. A vertex the count never visits still logs its verdict wherever it decides. It decides at the nominal value but not over a box, so it is on one record and absent from the other. That is again a parting on a reading the answer never used. On demand, nothing unvisited is read.

**A site that is unsound by reading, repaired by the reach reading: `curved_edges::fold` (unsure whether exhibited).** Two passages of one edge are read as two grazes only where their spread is decided past the band. Anything else, including a spread straddling Kε, is read as *one* meeting. The module's own doc says an edge met at two places reads nothing there. So "one meeting" is claimed at members where the code itself would refuse.
- As a reach reading: within gives one meeting, past gives two grazes, and a straddle sets the ray aside.
- On the head it is masked: the kept escalation stops the leaf certifying.

**Where the panic comes from (likely).** In the final state, an escalation in an answering attempt's frame is `unreachable!`, in release, as DESIGN `[failure.taxonomy]` makes every load-bearing check. A new site that catches a truly undecided reading and guesses then compiles, and panics in the first test that reaches it, at `f64` as over a box. That follows your PR 7700 ruling on `Parted`: a panic once its known causes are closed, the typed interim while P1 rows are open. The gate is mechanical: the census lists no `nested` site, and the workspace suite is green with the check switched on.

**Text: every sentence that changes.**
- **DESIGN `[verdicts]`.**
  - Old: "…it is posed so that the choice does not arise (a ray within the band of an edge meets the edge, half a crossing for each face the edge bounds; within the band of a vertex it reads nothing)."
  - New: "…it is posed so that the choice does not arise (a ray within the band of an edge meets the edge, half a crossing for each face the edge bounds; within the band of a vertex it reads nothing). Being within the band is itself a reading, decided where the distance lies below Kε at every member and refused only where it straddles Kε."
  - Why: today the sentence does not say how "within" is decided over a box. The next bullet makes every in-band enclosure an abort, so read together they make kind 1 an escalation.
- **ERROR-DESIGN E6.**
  - Old: "…That is sound on two conditions, each held by the reader's door: an attempt answers only from signs definite over the leaf, so it is by itself a proof of the answer at every member; and the recorded answer is all the reader hands its caller, so what the build does next depends on nothing an attempt read. An escalation on a node's log means a question ended unanswered, and the leaf bisects; …"
  - New: the same, with one sentence inserted after "…nothing an attempt read.": "An answering attempt's frame holds no escalation; one there is a kernel defect."
  - Condition 1 is left as written. With the `[verdicts]` clause, *within* is a definite reading, so "signs definite" is true of every kind. "Each held by the reader's door" is true today, because the head's keep stops any leaf certifying on an undecided reading, and it stays true in the final state, where the panic enforces it.
- This text lands with the unit that switches the panic on, not before.

**Decisions that are yours.**
1. **The `[verdicts]` clause above.** The rejected alternative is leaving "within" undefined over a box. That keeps a definite reading logged as an unanswered question, and a leaf the ray meets in band at every member is refused `SliverTerminal`.
2. **The E6 sentence above.** Rejected:
   - "An attempt's frame holds only readings its answer rests on…": a frame may harmlessly hold decided readings the answer did not use.
   - Re-wording condition 1: not needed once (1) holds.
3. **The second kind records nothing.** Rejected: recording it as superseded, which keeps a search's route on records outside the door.
4. **Panic once the gate above passes, with the head's keep as the interim under the open P1 row.** Rejected: a typed refusal kept permanently, which would describe a state only a kernel defect reaches.

## For the orchestrator
- **Moved since round 2, on facts:**
  - Kind 3: eager reading logs verdicts of unvisited vertices. `vertex` calls `decide_magnitude`, which records a verdict on every decided outcome. That makes "same record" false outside the door.
  - `[verdicts]`: the ray sentence (quoted, DESIGN line ~515) says nothing about deciding over a box.
  - "Each held by the reader's door": it is enforcement and true in both states. I withdraw my re-wording.
- **Per item:**
  1. Agreed: read on demand.
  2. Agreed: one text, above.
  3. `edge_meets` span: agreed (kind 2 where the far bound decides Negative, kind 3 where a graze is marked). `edge_gap::shown`: agreed it needs its own sentence. It is used only by `reaches_root_in_band`, a *sufficient* bound ("on a torus the bound is necessary and not shown sufficient"): in band gives not shown (the root is set aside), and a straddle sets the ray aside. If its not-shown branch holds whatever the truth, it is kind 2 and its straddle should take not-shown too. If not, its in-band "not shown" below zero is `fold`'s class. I did not read the consumer of the set-aside root; that unit settles it by reading.
  4. Agreed gate: no `nested` line in `scripts/gates/reader-door-catches.counts`, and the suite green with the check as `unreachable!`. The P1 row closes on that, not before.
- **Checked at `653fe28eb3`:**
  - the `[verdicts]` and E6 sentences quoted;
  - `shown` and its one caller;
  - `vertex`'s `decide_magnitude` and its `SetAside(kind, gap)`;
  - `fold`'s `== Ok(Positive)` test;
  - `splice_superseded` keeps verdicts;
  - `log_read` → `indeterminate` → `clearance::sliver` (a terminal first escalation is `SliverTerminal`);
  - `row_parity`'s shape.
- **Not checked:** `isolate`'s body; `side_reader.rs` whole; `shown`'s consumer; the running-count identity against the code's sign conventions (argued as mathematics).
- **Units, in order:**
  1. **Reach door** (k_stats, a verdict-recording band reading) with the `[verdicts]` clause. Closes kind 1 (`edge_gap::Reach`, `fold`'s spread), the straddle-ε loss in `Reach::escalated`, and the needle's `SliverTerminal` refusal.
  2. **One-sided door** (proved / not proved, records nothing). Closes kind 2 at `walk_kept`, `passes`, `line_patch::within`, `row_parity`, `isolate`, `first_count_as`'s `before`, and `edge_meets`' overtaken span bound; settles `shown`. Also removes these searches' routes from records outside the door.
  3. **Read on demand** in `edge_meets` (vertices, edge ends, and the gap asked only after `start` and the span filters). Closes kind 3.
  4. **Door loud**: `unreachable!` behind the gate, with E6's sentence. Closes this row's door part.
- **File whatever Ev decides:**
  1. `fold`'s single meeting over a spread straddling Kε. P1 if the drop prototype or mutant M6 is ever run; masked on the head. The measurement is a curved rim whose passage spread straddles Kε, comparing the leaf's answer with the members'.
  2. `first_count_as`'s `before` catch is not in the census's `nested` pins.
  3. `edge_meets` reads the gap before its filters (folded into unit 3).
- **Measurements:** neither changes the final state. A kept escalation in the tilted cut that is none of the three kinds is one more site, like `fold`. The final state would change only if a reading within the band at every member gives different sides at different members.
- Nothing built, run or pushed.
