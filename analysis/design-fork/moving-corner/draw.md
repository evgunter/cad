# Design fork: what the embedding question certifies beside a corner that moves across a family

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at 9269d104dfe.
- Statement of the problem: `briefs/design-moving-corner.md` at 8f89b69fc4c on `embed/w3-briefs`. All designers get the same statement.
- Draws at 2026-12-20T09:55Z:
  - arm byte 19 → **three designers**;
  - label byte 42 → (three: see below).
- Mapping (rule 3, three designers): 42 is not 255, and 42 mod 3 = 0, so **Fable 5.2 = A**. The two Opus 5.5 designers are **B** (the first dispatched) and **C** (the second).
- Dispatched concurrently, 2026-12-20:
  - A (Fable 5.2, configured `claude-fable-5-2`): `session_018u3gVFxiChakPSH28rYGLk`, 09:55:24Z;
  - B (Opus 5.5, configured `claude-opus-5-5`): `session_018u3gVKKfbaJYtXwJxKsdtH`, 09:55:27Z;
  - C (Opus 5.5, configured `claude-opus-5-5`): `session_018u3gVHxRPdAuFKJ7cBrimd`, 09:55:29Z.

## First reports (rule 4), as delivered

- **A**, 10:00Z (`A-report-1.md`):
  - recommends the question computing at the pair: E12 and PR 8421's "the lanes run at the pair", built for `injective`'s departure;
  - argument: the stopping reading is joint (the corner on its separator through it). Width ≈ the motion × the sine of the turn fits the row's table, so it is the lifted correlation E12 cures, not the members' own spread;
  - confidence `likely`;
  - rejected the framing in part (premise 1: "no reading reads the box twice" is wrong of the joint reading);
  - proposes ratified-text changes: a clarifying sentence in E7 (a read undecided because of a parameter leaves the leaf undecided, and E6 bisects it), and a reword of `[topology.tiers]`' "a stored bracket enters as itself";
  - asks for a measurement before the PR: the corner's offset from its own separator read exactly zero, on asks 11 and 17.
  - Token count: not yet reported by the harness at 10:01Z.
- **C**, 10:04Z (`C-report-1.md`, with its 10:04Z addendum on provenance):
  - recommends E12's door reaching the departure's anchored reads (the order-zero corner-on-its-separator reading, then the leans at a listed vertex), with the interval kept as the fast path; the drive, the budgets and the family verdict unchanged;
  - argument: `ψ = n(h)·(x − q(h))` at `x = q(h)` is zero at every member, but at Interval it is `n·(q − q)`, about the corner's motion wide. That is E12's founding defect, at a door E12 does not reach;
  - confidence `likely`;
  - rejected the framing in part (premise 1: the stopping reading reads the corner twice; the "members' own spread" frame is wrong);
  - changes no ratified decision. The means of the order-zero reading in `[topology.tiers]` changes with the code. Its addendum traces "a stored bracket enters as itself" to Ev's wording (PR 6821, 87db1f5bc3) and keeps it;
  - holds the whole walk at `T` defensible but a lean against; asks for the same probe as A before the PR.
  - Token count: not yet reported.
- **B**, 10:05Z (`B-report-1.md`):
  - recommends a frame-relative departure: present each piece beside a shared part by how it leaves that part, so the part's position and its motion cancel; the frame's signs read through E12's door; the family promise unchanged;
  - argument: one interval carries two widths, the stored residual (an error the proof concedes within ε) and the members' motion (no error), and the question concedes the motion as error. Hence the band-wide threshold;
  - confidence `likely`;
  - rejected the framing in part (premise 1: the relative readings are the members' motion, not each input's own spread);
  - proposes ratified-text changes: the order-zero sentence of `[topology.tiers]` ("motion is no offset", with a new means), and a sentence in E7 (the inner walk reads a family through E12's door);
  - asks for two checks: `sign_on`'s `zero_on`/`banded` failures in ask 11 with ψ at one member; and why the carrier arm (the cap's own plane) fails.
  - Token count: not yet reported.

## Agreement after the first reports

- All three agree on the diagnosis (the stopping reading is a relative/identity reading whose correlation the Interval lowering drops: E12's defect), on rejecting the drive (C/D) and weakening the promise (E/F), and on refusing being no final state.
- They differ on the means and its scope:
  - A: the question at the pair (PR 8421's "the lanes run at the pair"), with a parameter-undecided read leaving the leaf to E6's bisection;
  - B: a frame-relative presentation beside shared parts, its signs through E12;
  - C: E12's door at the departure's anchored reads only, the interval as the fast path.
- On ratified text they differ too: A (E7 sentence, the `[topology.tiers]` bracket sentence), B (the order-zero sentence, E7), C (none, the means only).
- Reconciliation waits for the measurement all three asked for (the docbox lane, on `embed/round-hole-notch-measure`).

## Round 1 (dispatched 2026-12-20 10:31Z)

- **Measurement** (docbox lane, `embed/round-hole-notch-measure` @ f280c02111):
  - The stopping read is `sign_on`'s `Zero::Point` arm: the corner value of a separator built through 9v1, read at that same vertex. The width is about 2× the vertex's motion over the leaf; every member reads exactly 0.
  - A test-only switch reading that value as 0 certifies asks 11 and 17 (0.2 s) and the reviewer's V notch at t ∈ [0.5, 0.501]. Wider V-notch ranges still refuse (not traced).
- **Shown to all three** (A, B, C, each in its own session): the three first reports verbatim, the measurement verbatim, and five questions (`briefs/design-moving-corner-round1.md` @ 9ecd4314839 on `embed/w3-briefs`):
  1. the recommendation now;
  2. the scope;
  3. the soundness of the narrow means;
  4. ratified text;
  5. falsified premises.
- **B, round 1** (`B-report-r1.md`, 10:30Z):
  - Moves to the narrow means: the order-zero corner value read at `T` through E12's door, keyed on the anchor's provenance rather than the vertex key. It withdraws the frame-relative presentation as this unit.
  - Ratified text: none in principle; the order-zero "Today's means" sentence is reworded with the code. B withdraws its E7 sentence until the wide-range trace.
  - Holds the door over "zero by construction", which overclaims by the vertex residual.
  - Confidence: the means likely; the final state sure.
- **Further measurement, dispatched 10:31Z** (B's §2; the share-nothing lane, `embed/moving-corner-scope-measure`): the V notch at ±0.05/±0.1 with the switch on, classified by stop; the plate V tip and the slot floor, with the switch off and on.
- **A, round 1** (`A-report-r1.md`, 10:31Z):
  - Moves to building the one read now: the corner's offset from a separator listing its vertex, read at the lane scalar through E12's door and decided within ε, not set to zero. One shape is a per-face, per-vertex offset δ, with `corner_value` reading n·δ.
  - "The whole lane at the pair" stays the stated end state, not work for now.
  - Ratified text: none. A withdraws its E7 and bracket-sentence suggestions; if this goes to Ev, it is as a report that PR 8421's deferred lane is crossed.
  - Falsified: its own sin(turn) fit; B's frame premise; C's "the corner is spelled from the same stored vertex".
  - Must-refuse rows at topo level: a crossing at some member; a real residual; a listed but unanchored vertex; parity; a member row.
- **After round 1 (A and B in):** A and B now agree on the means (E12's door at the order-zero read, not zero by construction) and on no change of principle. They differ only on whether the order-zero "Today's means" sentence is reworded (B) or left (A). C is pending.
- **C, round 1** (`C-report-r1.md`, 10:32Z):
  - Moves AWAY from the door. Where the separator was built through the vertex, the order-zero offset is read from the construction plus tier 3's residual fact, not decided again; a `Banded` listing keeps the value read. This holds at every scalar.
  - Arguments:
    - the door's first-order remainder is about 1e-4 at ask 11, far above ε, wherever the normal form does not cancel;
    - 120k of the failing reads are Graph roots, which E12 cannot express;
    - the question must not re-decide tier 3's facts.
  - Ratified text: the order-zero "Today's means" sentence is reworded (construction plus tier 3's fact).
  - Withdraws its ranking against the whole walk at `T` (that is PR 8421's decided state) and asks to unpark the lift row's `injective` line.
- **After round 1:** a split on the means.
  - A and B: the door, which encloses the actual offset; zero by construction overclaims by the residual.
  - C: construction plus tier 3's fact, because the door does not settle the measured read unless it cancels exactly.
  - A says it need not cancel (the corner is spelled from the piece's frame). Together with C's remainder estimate, that would mean the door does not cure asks 11 and 17. This is the question beneath the split.
  - On text: A none; B and C each reword the means sentence, differently.

## Round 2 (dispatched 2026-12-20 10:33Z)

- **Shown to A, B and C:** the three round-1 answers verbatim, the orchestrator's reading of the split, and four questions (`briefs/design-moving-corner-round2.md` @ 9403addf32c):
  1. trace the corner's and the anchor's spellings at ask 11 (do they reach one normal form, and what is the first-order enclosure);
  2. whether tier 3 holds a per-face, per-vertex residual fact for the presented point;
  3. answer the other side;
  4. the recommendation now.
- **Round 2 answers** (A 10:35Z, B 10:35Z, C 10:36Z; `*-report-r2.md`): all three traced the code.
  - **What they found:**
    - The anchor `q` of the one-line plane is the shared edge's line at a mid parameter, not the vertex.
    - The corner is that line's end, projected onto the cap's plane through the chart (`chart_line`/`segment`), not the stored vertex.
    - The offset splits into n·(L_e − L_mid), which is exactly 0 by n ⊥ d (this is where the whole interval width lies), and n·(P(L_e) − L_e), the line's end off the plane (a real residual).
    - Tier 3 keeps no per-vertex residual, but check 5 (planar-boundary containment, `validate.rs` ≈9109) decides the second term at the band, at `T`.
    - The graph root is not iterated (A's correction; B and C withdraw that claim).
  - **Positions:**
    - B moves to C's refined means: the constructor's identity plus a bound from the passed gate (check 5; D4's end residuals), never an assumed zero.
    - C refines to the two-part read: the along-part is zero by construction; the residual comes from check 5 where the corner is presented from the separator's own carrier on a plane; otherwise a value read, through the door once `T` reaches it.
    - A moves to "compose tier 3's measured residuals, decided within ε, never assumed zero", and holds that summing residuals is not conceded. C's cross-edge case falls back to a value read, which answers that.
  - **Text:** A says no change. B and C reword the order-zero "Today's means" sentence (differently). All three say the principle is unchanged.
  - **The measurement all three name** (C's §1): at asks 11 and 17, which `planes_through` arm built ψ, which route presented the corner and from which edge, and the widths of the two terms separately.

## Round 3 (dispatched 2026-12-20 10:39Z)

- **Shown to A, B and C:** the three round-2 answers verbatim, the candidate agreed means, and four questions (`briefs/design-moving-corner-round3.md` @ 8bc7f9e289b):
  1. agreement with the candidate means, as C's two-part read;
  2. text, and whether anything needs Ev;
  3. what the unit is if the corner is presented from the other edge;
  4. confidence.
- **The trace measurement** is the first item on the share-nothing lane's scope job.
- **Round 3 answers** (B 10:37Z, C 10:37Z, A 10:38Z; `*-report-r3.md`): **all three agree on the means.**
  - **The means:** (i) the part along the carrier the separator is built through is zero by construction and is not read; (ii) the rest is decided at the band, from check 5 where the corner is presented from that same carrier on a plane, and by value elsewhere.
  - **Tightenings:**
    - B: the bound carries the frame's departure from orthonormal.
    - C: name the spelling (the plane's projection of the listed edge's carrier at a parameter inside check 5's span).
    - A: key (i) by a derived type (the separator carries the edge it was built through, the corner the edge it was presented from) rather than a declared allowlist.
  - **Text:** all three say the order-zero "Today's means" sentence changes with the code, on the means side of PR 9181's ruling, and that nothing here needs Ev's decision. Ev is to be told, not asked: `injective` is crossed at width (PR 8421's lane at the pair).
  - **Within ε against at the band:** B and C would file it as its own row; A reads the two as consistent.
  - **Still open, decided by the dispatched measurement:**
    - whether asks 11 and 17 take the shared-edge plane with the corner presented from that edge (the case is cured);
    - the other edge (all three: present the corner from the listed edge, a presentation choice to be shown to hold the face's part);
    - the vertex-alone plane's off-edge piece (A: a chain of residuals whose sum is decided at the band, with check 5 keeping its margin; B and C: by value, or the door, the larger unit).
- **Outcome: reconciled with no question for Ev.** Rule 1 makes a row only for a fork that goes to Ev as an `[ev]` PR, so this fork is not a row. The unit is built from the agreed means once the measurement says which arm and route the measured asks take, and its PR tells Ev of the means change.
- **10:41Z, the docbox lane's additions** (f4ef9708fc): ask 11's failing `Zero::Point` reads by source.
  - About 286k come from `one_shared_vertex` planes (the vertex-alone arm, A's round-3 gap), about 120k from the shared edge's line plane, about 120k from Graph reads, and about 78k from carrier-arm corners with no On (cap plane z = 1 against the wall's corner, presented through the wall's tilting frame).
  - The corner is read off a corner edge's lifted carrier at its span end (`Rim::plane_chart`). The offset is exactly 0 only when that edge is the separator's own; off the other edge, it holds only to within tolerance.
  - **The decisive run is dispatched** (the share-nothing lane): restricted switches (S1) the line plane with the same edge only (the agreed means), (S2) the line plane with either edge, and (S3) the vertex-alone plane only, at asks 11 and 17.
- **Round 4** (the reach), dispatched 2026-12-20T12:3xZ to A, B and C. The brief is `briefs/design-moving-corner-round4.md` @ `2f0977da86e`, on `embed/w3-briefs`. Why: the scope measurement (`embed/moving-corner-scope-measure` @ `c0ecaaeb46`) shows S1 (the listed edge) certifies none of the asks. The round hole needs S2 or S3, the slot S3, and the notch S2 ∪ S3. Two designers had flagged the off-edge reach in round 3. The orchestrator's interim call, "S1 plus re-present from the listed edge, no S3" (sent to the builder at 12:0xZ), is withdrawn pending this round. The builder keeps to the S1 core.
- **Round 4 in** (12:36–12:37Z). All three agree that S2 and S3 are covered, that the frame part's concession is a fact in the reals, and that the principle is unchanged. They split on the means:
  - **A and C:** spell the corner from the separator's anchor. That is E's end under a line plane (re-present from the listed edge), and the stored vertex under a vertex-alone plane (A: check 3's point incidence; C: `P_F(v)`, check 3). One residual and one check per read, with no sum. A sum of two band-level facts would change what the clause concedes (ε against 2ε, "not summed"), so it is Ev's call, and both avoid it.
  - **B:** compose the recorded residuals on every arm (check 5 plus the carrier-end residuals, as recorded values summed at the band), with no re-presentation. B argues that re-presenting moves the face's sector and needs its validity re-proved, and that S3 lists no edge. B reads "not summed" as not forbidding the composition, which needs tier 3 to record bound values, not passes.
  - All three flag ε against the band (to be filed as its own row).
- **Round 5** dispatched: each designer is shown the other two's round-4 reports.

- Round 5 sent 12:39Z (brief `briefs/design-moving-corner-round5.md` @ f7e4fa25c05). A in at 12:40Z: **moves to B's means**. Recorded residuals are composed and the sum decided at the read's level. The value read stays the first attempt, and the composed bound is read only where it leaves the read unsettled. A's grounds:
  - `two_edges` already treats e2 as passing through e1's end, so the sector is symmetric in the origin spelling.
  - "not summed" binds the conceded crossing against the shared part's own error, not parts of one offset; this was read from PR 9439.

  A finds nothing for Ev. A asks for a row on the frame's unread second-edge end residual.
- C in at 12:40Z: **moves to composition**, refined. Each term carries how it was decided: an identity counts 0, a value read counts its upper end, a band pass counts the band. The sum is decided at the read's level.
  - C finds that S3 (origin at P_F(v)) is not symmetric: both axes become chords, so its hold needs a new argument.
  - On the text: "not summed" separates the conceded crossing from the shared part's own error. Summing band passes would break "decided within ε", not "not summed".
  - Nothing in the means is Ev's. The ε-against-band mismatch is Ev's, on its own row.
- B in at 12:40Z: **moves to the anchored spelling**. Its round-4 sector objection is answered by its own trace: the sliver is symmetric for S2, and for S3 each rim concedes its own edge's end residual.
  - The origin is chosen once from the near-set, because px and py are presented before the separators.
  - On the provenance (PR 8533 decision 4), "not summed" forbids double-charging ε, not composing. Composing *passes* bounds at 2× the level undecided, which would be Ev's call. Composing values is a fallback.
  - Nothing in the means is Ev's. The ε-against-band mismatch is Ev's, separately.
- Positions crossed. Agreed by all three:
  - the final state is unchanged;
  - nothing in the means is Ev's;
  - band passes are never composed;
  - a row for the unstated `two_edges` sliver (A, B);
  - a row for ε against the band.
  
  Round 6 put an orchestrator proposal to all three.
- **Round 6, 12:41Z: CONVERGED. All three ACCEPT the proposal** (brief 7ecb55023a3).
  - B's notes:
    - the item-2 row must place the held poke at the vertex end; a residual-wide poke at mid-rim must not be held;
    - the text should say that "two passes never decide" falls out of the decision-kind arithmetic, so that no one later adds a pass exemption.
  - A's expectation: an off-edge piece read under the vertex-alone plane is two facts (check 5 plus the end residual). So C's probe runs first and counts two-fact reads per ask. If any are on a certifying path, items 1 and 3 are one unit. The reworded sentence names the fallback only if it is built.
  - C's condition on item 2: the argument must say where the sliver's crossing is conceded. Either (a) the departure's sign holds there, beyond a stated distance from v, or (b) the sliver is conceded inside the one distance as a recorded value. C does not block on it: it is pre-existing, so it becomes the content of the sliver row, and item 2's build cites that row.
  - Nothing goes to Ev from this fork; the means sits inside the agreed principle. The "within ε" against "at the band" question is filed as its own row for Ev. No fork-log row is written (it is written only for forks that go to Ev).
