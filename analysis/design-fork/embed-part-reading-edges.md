# Design fork: what the boundary-part reading asks near the other face's trim, and of an edge that meets what is shared

Program EMBED. Protocol `d327ffb520` (`docs/DESIGN-FORK-PROTOCOL.md`).
Items: `work/embed/the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs.md` (the asks' unit) and `work/embed/no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question.md`.

## Draw

Drawn 2026-12-06T08:10Z, two `/dev/urandom` bytes (`od -An -N2 -tu1 /dev/urandom`): **164, 75**.

- First byte 164: not below 86, so **two designers**.
- Second byte 75: odd, so **Fable is A, Opus is B**.

Designers: the two agents of the fork on PR 8452 (`analysis/design-fork/what-the-lever-beside-a-shared-edge-is-measured-from`), resumed with their context of that fork, since this one is about the reading they recommended there: A = the Fable agent, B = the Opus agent (in that fork too, by its own draw). Both resumed concurrently with one identical statement of the problem, 2026-12-06T08:12Z. Exact versions to be confirmed from each agent's transcript after its report.

## Dispatch

Both resumed at 2026-12-06T08:12Z with the statement in `embed-part-reading-edges-statement.md` beside this file, word for word the same to each. The statement names no candidate answer; it says a further measurement is running on the prototype (how the window and cost depend on how cells are split and placed) without saying what is being tried.

## Models, as the harness reports them

Read from each agent's transcript after its first report (`"model"` fields of its turns): A = `claude-fable-5-2` on every turn (**Fable 5.2**); B = `claude-opus-5-5` on every turn (**Opus 5.5**).

## First reports (recorded before any reconciliation)

Both in by 2026-12-06T08:19Z; verbatim beside this file (`…-A-first.md`, `…-B-first.md`). Neither saw the other's.

| | A | B |
|---|---|---|
| **1. Near the other face's edge** | Keep "more than the band clears it". The band is spent twice (placement drops a cell only when it clears the trim by the band, then the distance is asked against the band again). Final state: a part's least distance is the lesser of (i) its distance to the other face's boundary, read edge against edge, and (ii) its distance to the face's inside, where once (i) is more than the band the surface within the band of the part holds no trim, so one point says on or off. Rejects "only shrink placement's margin to ε" (window narrows to (10ε, 11ε], cost stays). | Keep "more than the band clears it". The window is a placement defect: a cell is decided outside once the trim clears it by the edge's certified error (≤ ε), not by the band ("a resolution chosen ahead of the decision"). The flap then passes; a floor refusal is "ambiguous", named, not Budget. |
| **2. An edge that meets what is shared** | Asked too, past where it first clears the band; an edge that never clears refuses over its whole length. One sentence covers parts as the case with no first stretch. | Conceded only up to its first point decided more than the band from the other face; the rest asked as a part. |
| **3. Wholeness** | One point more than the band from the other face shows it; a part or neighbour edge that cleared is such a point. | Cleared by one decided witness; refuses "wholly within the band" only when every point is decided so, else a typed Budget. |
| **4. The flat-face formula** | Out of the clause (a bound from below that only clears is already covered). | Out of the clause. |
| Confidence | 1 likely (form closes the window: likely; cost beside curved trims: unsure); 2 likely; 3, 4 sure | 1 likely; 2 likely; 3 likely |
| Rejected the framing | Yes, on 1: the "stated limit" put to Ev on PR 8452 is not a limit of the rule but of one way of building its bound. | Yes, on 1: the window is a defect of placement, not of the reading. |
| Proposed changing ratified text | Yes: three sentences of `[topology.tiers]` (the parts sentence, the bound sentence, the wholeness/formula sentence). | Yes: `[topology.tiers]` (the neighbour-edge concession, wholeness, dropping the formula sentence). |
| Tokens, first report (harness) | 323,103 (9 tool uses, 439 s) | 328,836 (10 tool uses, 311 s) |

**Agreement on the final state:** 2, 3 and 4 agree. On 1 both keep the promise and both withdraw the limit; they differ on what replaces the present bound: A a two-reading form with no placement margin in it, B the same cells with placement's margin lowered to the edge's certified error. A's report names B's kind of answer as an alternative and argues against it; B's has not seen A's. So a round on item 1.

## Round 2 (2026-12-06, out about 08:20Z; both back by about 08:24Z)

**Dispatched:** A and B, each told to read the other's first report whole (`…-B-first.md`, `…-A-first.md`), and asked what moved it, whether its argument on item 1 is answered, which change is the root, and for one text. Each was also told: placement's band margin has no provenance findable in a shallow checkout and no ratified sentence; the prototype lane is measuring both candidates (M6); the earlier split-and-placement measurement is not in. Reports verbatim beside this file (`…-A-r2.md`, `…-B-r2.md`).

**What moved.**
- **A** moved on item 1: B's change to placement is the root of the window and A's reading alone leaves the walk's window open; withdraws "only shrinking the margin keeps two decisions stacked"; takes B's residue (a gap within the trim's certified error of the band's top refuses as ambiguous, not by budget). Keeps "the cost stays" under B's change alone. Adds a fact: the station door (`place` → `contfp`) is banded too, so the margin has to move in both steps of placement. On text: now says item 1 needs NO clause change (the sentence already says "decided outside its trim"; the two-reading form belongs on the crate page); takes B's frame for the neighbour-edge sentence and B's typed wholeness refusal; keeps "an edge that never clears refuses".
- **B** moved on item 1: A's two-reading form decides the part exactly against the band and has no cell-filling cost; B's cover-only form kept the cost. Corrects A's sentence to "one point of each connected piece". Keeps placement's margin as the root. On text: takes A's sentences for items 1 to 4 ("stretches", "first decided clear"), keeps the typed wholeness refusal, puts placement's margin in `crates/topo/README.md`'s `cell_region` row.

**Where they stand after round 2: one final state.** Placement decides at the trim's certified error (both of its steps), for every reader; near a trim a part is read against the other face's boundary edge against edge, and where that is more than the band one placed point of each connected piece of surface says on or off; a neighbour edge is asked past where it first clears the band and refuses if it never does; wholeness is one witness point with typed refusals; the formula sentence goes. Both `likely` on 1 and 2, `sure` on 3 and 4.

**What is left is wording only, and they crossed:** each took the other's first-report text. A now leaves the item 1 bound sentence as ratified and edits two sentences; B rewrites three. "past where it first clears the band" (A) against "until it is first decided clear of the band" (B). So a short round 3 for one text.

Tokens as the harness reports them at each agent's stop (cumulative context of the resumed agent): A 343,611 after round 2 (3 tool uses, 113 s); B 341,943 after round 2 (1 tool use, 77 s).

## Round 3 (2026-12-06, out 08:23Z; both back by 08:26Z) — wording

(Correction to the round 2 heading: both round-2 reports were back by 08:23Z.)

**Dispatched:** A and B, each told to read the other's round-2 report whole, with my statement of the one final state (both confirmed it, each adding a precision: B, the neighbour-edge rule applies from each place an edge meets what is shared; A, placement's margin moves in both of its steps) and four wording questions: the item 1 bound sentence (rewrite or leave), the neighbour-edge sentence (two frames; "first clears" against "first decided clear"), where placement's margin is written, and A's fact about the station door (put to B, who confirmed it by reading). Reports verbatim beside this file (`…-A-r3.md`, `…-B-r3.md`).

**What moved: the texts crossed again.**
- **Bound sentence.** A now takes the rewrite ("the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside…": it is an identity of the number, and the old sentence describes the reading being replaced). B now takes no clause change (the number is defined by "least distance to the other face as trimmed"; both readings are ways of bounding it; the two-reading form goes on the crate page).
- **Neighbour-edge sentence.** A takes B's round-2 frame ("each edge of either face … over all of it but the stretches … until it first clears the band"); B takes A's round-2 frame (the parts sentence kept, "and each edge that does, past where it first clears the band from each place it meets what they share"). Both now say "first clears" (B dropped "decided": the rule should be geometric) and both cover an edge that meets what is shared at both ends. Same meaning, two frames.
- **Placement's margin.** Both: the `cell_region` row of `crates/topo/README.md`, landing with the code. A adds an optional sentence for `[tolerance.measure]` ("A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own"); B says no DESIGN sentence is owed (`[tolerance.measure]` and `[tolerance.residuals]` already cover it).
- **Wholeness.** One content, two sentences.

**The final state is unchanged and agreed.** What differs is which sentences of `[topology.tiers]` are edited and whether `[tolerance.measure]` gains one.

Tokens at stop: A 362,059 after round 3 (5 tool uses, 291 s); B 354,541 after round 3 (1 tool use, 53 s).

## Closing round (2026-12-06, out 08:27Z) — one draft to sign

Because the texts crossed twice, both were handed the SAME draft of the edited passage (`…-draft-passage.md`, assembled by the orchestrator from the two round-3 reports: the parts sentence kept plus the rest of each meeting edge from each place it meets what is shared; one wholeness sentence), each shown the other's round-3 report, and asked to sign or amend it and to state its own view, without deferring, on two choices: the bound sentence left as ratified or rewritten to the two-reading form; `[tolerance.measure]` unchanged or with A's sentence. "Indifferent" allowed; a difference goes to Ev as a one-line choice.

**Closing round, back by 08:31Z** (verbatim: `…-A-closing.md`, `…-B-closing.md`).
- **Frame.** B signed the draft as written. A signed it with one sentence amended, frame kept: "the rest of each unshared edge that does meet it, past where the edge, followed from each of its ends on what they share, first leaves the band of that face (an edge that never leaves it refuses)". Reasons: as drafted a shared edge "does meet" what is shared and never clears, so every adjacent pair refuses; "clears the band from each place it meets" can be read as distance from the shared vertex; a closed edge through one shared vertex has two ends there.
- **[BOUND]: crossed a third time.** B chose 2 (rewrite), saying its round-3 position was a move to converge. A chose 1 (leave as ratified) for a new reason: the ratified sentence stays true under the two-reading form (surface decided off the face a connected piece at a time is still "what is decided outside its trim"), so it is true in every outcome of the measurement; the rewrite names a method before it is measured beside curved trims and drops the answer to Ev's question on PR 8452.
- **`[tolerance.measure]`: agreed**, both choose the added sentence ("A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own.").
- Tokens at stop, as the harness reports them: A 97,512 (5 tool uses, 279 s; the figure dropped, so the agent's context was compacted on resume); B 366,397 (1 tool use, 55 s).

## Last round (2026-12-06, out 08:32Z)

B shown A's closing report, asked to sign A's amended sentence or amend it, and to hold or move on [BOUND] given A's new reason. A shown B's closing report, asked to hold or move on [BOUND] given B's reasons. Both told a remaining split goes to Ev as a one-line choice.

**Last round, back by 08:33Z** (verbatim: `…-A-last.md`, `…-B-last.md`). A held choice 1 on the bound sentence (an identity holds whether or not the clause states it; what stating it adds is a prescription; the `[tolerance.measure]` sentence answers "the phrase the window was built from"). B moved to choice 1 on that argument and signed A's amended neighbour-edge sentence. **Agreed on every sentence; no split goes to Ev.**

Tokens at stop, as the harness reports them: A 105,194 (6 tool uses, 340 s); B 82,419 (1 tool use, 92 s; the figure dropped, so its context was compacted on resume). The harness gives a context size at each stop, not a per-round spend; the figures in order are A 323,103 / 343,611 / 362,059 / 97,512 / 105,194 and B 328,836 / 341,943 / 354,541 / 366,397 / 82,419.

## To Ev

`[ev]` PR 8521, opened 2026-12-06T08:34Z on `embed/ev-part-reading-edges` (DESIGN edit `82bc3d02d2`; fork-log row, recommendation half, `a547c69bc6`). The body carries each designer's `For Ev` as it stood at the end: the closing-round section with the designer's own last-round replacements applied (`…-A-ForEv-as-sent.md`, `…-B-ForEv-as-sent.md`), labelled A and B, no model named. The mapping (A = Fable 5.2, B = Opus 5.5; bytes 164, 75) goes into the row's second commit once Ev has answered.

## Ev's decision (recorded 2026-12-06T18:42Z)

Ev on PR 8521, 2026-12-06 18:23Z: "this is probably good, but some of the sentences in DESIGN.md are getting extremely long and (at least to me) confusing". Taken as the recommendation accepted; the readability complaint is answered by PR 8608 (the passage in short sentences, no decision changed). Merged at be02a9876b. The fork log's row carries the decision and the label→model mapping (commit 8116f1ebfa on the PR's branch, now on main).
