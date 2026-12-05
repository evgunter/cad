# Design fork: what a leaf whose replay differs from its witness other than by a turned sign is (BOXFINISH)

Protocol: ddd201f411f (`docs/DESIGN-FORK-PROTOCOL.md`, the last commit on `origin/main` touching it at dispatch). Item: `work/boxfinish/a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing.md` (P1, M, design), on `boxfinish/orchestrator` at dispatch. `docs/ERROR-DESIGN.md` E6 decides the case today, so this fork is expected to go to Ev.

## Draws (2026-11-24, 09:14 UTC, at dispatch)

| Byte | Value | Meaning |
|---|---|---|
| arm | 72 | below 86: THREE designers (one Fable, two Opus) |
| labels | 116 | not 255; 116 mod 3 = 2: Fable is C; the two Opus designers are A and B in dispatch order |

Mapping: **A = Opus 5.5 (first dispatched), B = Opus 5.5 (second dispatched), C = Fable 5.2**. Versions as configured at dispatch; confirmed from each session's served model when the reports are in.

The statement of the problem (identical for all three) is `probe/briefs/designer-parted-path.md` on `boxfinish/briefs` at `416eb1b3c5d`; it names no candidate solution. Exposures to a candidate, as hypotheses: the item says the question is whether a parted path is "refused mass, or a leaf not proven that a narrower box may re-align"; the program's log entry of 2026-11-24 records the orchestrator's withdrawn ruling (a typed not-proven outcome that bisects).

## Sessions (dispatched 09:16 UTC, concurrently, one statement of the problem; checkout `boxfinish/orchestrator` at `cbc9453b153`)

| Label | Model (configured) | Session |
|---|---|---|
| A | Opus 5.5 (`claude-opus-5-5`) | session_013QoYWXNnnWWx7RxrwELkDi |
| B | Opus 5.5 (`claude-opus-5-5`) | session_013QoYWXaM4QLJXkeQhLCfJ6 |
| C | Fable 5.2 (`claude-fable-5-2`) | session_013QoYWXLcZJhHKTUmqHHSMo |

## First reports (recorded as delivered, before any reconciliation; all three in by 09:25 UTC, raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/` at `e14ae2f4cb5`)

| | A | B | C |
|---|---|---|---|
| Answer | The certificate compares CHOICES; a leaf's checks are its own (each definite and passing over the leaf). A turned choice is `FlipCrossing`, named, non-empty by type. A parting at a pruning query bisects. Any other parting is a kernel defect and fails loud (bisects until every steering branch is logged or marked). Kernel parity by a zero-width replay instrument. | The certificate compares the BUILD (per node: standing and names), not the decision log; the log explains. Built otherwise: `FlipCrossing` naming the first node that does, with the turned decision as cause where there is one. Nothing lies between. Kernel parity by an instrument and a `debug_assert`. Fallback if name tables are not a complete record: choices-only gate with a parted leaf unsettled. | Type a decided-different leaf as Turned or Parted. Turned (same question, opposite definite answers; a turned CHECK counts, role carried): `FlipCrossing`, named. Parted: unsettled, bisect on the parting node's reads, `ReadsNoVariable` or `Budget` at the floor; never `FlipCrossing`. The whole record stays the gate. Corpus parity test at the nominal. |
| One line of argument | Comparing checks with the witness tests the kernel's lanes against each other, not the document; predicate flips are the only places topology changes. | The gate compares a record of how the leaf decided when the claim certified is what it built; the log can prove "same" and never "different". | Equal vectors prove the same build and the converse is false; each terminal refusal rests on a proof that splitting cannot help, and a parting has none. |
| Confidence | likely | likely (name tables' completeness: unsure) | likely (bisect over terminal: pending a measurement) |
| Rejected the framing | Yes: the three states mean different things. | Yes: the question is one level too low (the gate compares the wrong thing). | Partly: E6 is silent on the parted case, it does not decide it. |
| Proposed changing ratified text | Yes: E6's certified bullet and no-flips bullet. | Yes: E6's leaf-protocol conditions (first two bullets). | Yes: the first sentence of E6's no-flips bullet. |

Agreement at first report: `FlipCrossing` non-empty by type; `is_empty` and `FlipUnfounded` go; a parted leaf is never a `FlipCrossing`; kernel self-disagreement is an instrument's question. **Split, three ways, on what the certificate compares** (choices; the build; the whole record), and so on a turned check and on check sequences that differ.

Served models at first report: not yet read from the sessions.

## Round 1 (dispatched 09:32 UTC)

All three shown the other two's first reports and `probe/briefs/fork-parted-path/round-1.md` (the table of where they stand, four questions, three facts they contradict each other on to check against the tree).

Round-1 replies (all three in by 09:35 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-1.md` at `be616078d88`):
- **A moved to B's gate** (the build): a lane choice is logged as a choice (`closed_form_shown`), so a gate on the log refuses a leaf whose cells are the witness's at any strictness; withdrew the fail-loud arm for a parting away from a pruning query. Found the check that passes with either sign it had not found (`edge_wedge_over_as`, `Role::Check`).
- **B did not move**; its three facts (a crease's `DIHEDRAL_SIGN` at tier 3; `walk_pairs` handing pairs to `pair_verdict`; `pn_axis_normal` through `closed_form_shown`) strengthen it. Named the structural record (standing, cell names, bounding cells, glued coincidences) if name tables alone are not complete.
- **C moved to B's gate**, withdrew the whole-record gate ("the stand-in kept after showing it is one") and its side-reader objection (`side_read` is recorded once as a choice), and added that the build be compared as standing plus named cells plus incidence.
- All three name the same fallback (the gate on choices and standings; a parting bisects; nothing in the drive panics) and the same first measurement (the build's record is complete and scalar-independent).

**Reconciled after one round: agreed.** Put to Ev as `[ev]` PR 7700 (`boxfinish/ev-leaf-certifies-on-the-build`) at 09:44 UTC with E6's two bullets as the diff and the three round-1 `For Ev` sections verbatim, labelled A, B, C. Row 7700 (three-designer table, the recommendation half) is on that branch. Tokens per label (first report / total) and the mapping are filled in once Ev decides.

## The measurement contradicts the reconciled recommendation (11:05 UTC); PR 7700 on hold

M13 (`probe/M13-REPORT.md` on `boxfinish/probe-build-record` at `447298e0b`): the record exists and is scalar-independent (0 differences in 10,872 builds of equal standing), and it separates no known flip: every one of today's 661 `FlipCrossing` leaves holds the witness's record, 660 of them a turned choice, the planted-flip fixture among them. The test all three set for the record ("leaves either side of known flips differ in it") fails. A comment and a hold in the title went on PR 7700 at 11:06; Ev had not answered.

## Round 2 (dispatched 12:08 UTC)

All three shown M13's report and `probe/briefs/fork-parted-path/round-2.md` (what was found; five questions: is certifying every known flip the right outcome or the sign of a wrong record; what a certificate claims and to whom; what `FlipCrossing` is for when no decided leaf builds another record; the fallback; what is measured or built first).

Round-2 replies (all three in by 12:11 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-2.md` at `9a154f43411`):
- **All three withdrew the cells gate** on the measurement, and all three now hold that a leaf across a turned structural choice is not the witness's part.
- **A moved** (back to its first gate, changed): choices and standings against the `f64` witness; checks the leaf's own; a turned choice a named flip; a parting refused at once under its own class, never bisected (partings are present at zero width, 0 at a pruning query).
- **B moved** to the same gate as A, in the same terms ("a part of the nominal's form"); a standing change is a flip only when the failure is proven definite.
- **C moved** to its round-0 gate (the whole record, a turned check a flip, a parting bisected) with a new reference: the leaf is compared with the nominal's own replay at the box scalar over a zero-width box, which must build what the `f64` witness builds (the cell record's one job), else the drive refuses whole. Its fallback is A's and B's gate.
- Positions moved and did not meet: A and B agree; C differs on the reference, on checks and on a parting.

## Round 3 (dispatched 12:13 UTC)

All three shown the other two's round-2 reports and `round-3.md` (the table of where they stand; the reference; checks; a parting; whether they now agree).

Round-3 replies (all three in by 12:14 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-3.md` at `8814e87e01b`): **the positions crossed.**
- **A moved to C's round-2 lead** (the same-lane reference, the whole record, a parting bisected), amended: the reference is tied to the `f64` witness by its LOG (decided, the same choices, no turn, no parting), since a tie by cells would pass the lanes' contradiction at one point.
- **B moved to C's round-2 lead** likewise, amended: the tie also refuses a choice turned between reference and witness (a parting between lanes tolerated); no `f64` fallback reference.
- **C moved to A's and B's round-2 gate** (the `f64` witness, choices and standings, a terminal named `Parted`), withdrawing its reference on two objections (the tie is blind to what a choice decides; an undecided reference) and withdrawing the comparison of checks (a side reader's ray decision is a check whose other sign is not the part's shape).

## Round 4 (dispatched 12:17 UTC)

All three shown the other two's round-3 reports and `round-4.md`: the table, the arguments each side must answer, and a request to state each recommendation as a function of a measurement now running (M13b: the reference on every driven document; the 2,505 decided leaves re-sorted against it by the whole record and by choices; the six lane pairs labelled; turned checks), so that the numbers decide it.

Round-4 replies (all three in by 12:19 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-4.md`): **the positions crossed back, and narrowed.**
- **A moved back** to the `f64` witness, choices and standings, a terminal named `Parted` (C's round-3 state "as it stands"): its own log tie made the reference redundant on choices, and checks mix shape (`dihedral_sign`) with an instrument's route. Adds: a turn on a leaf that holds the nominal is a kernel defect; anything that is the part's shape is recorded once as a choice where it is decided.
- **B moved back** likewise, adding the same site repair (a crease's convexity read in the finished-body check is answered once as a choice, the `side_read` pattern).
- **C moved** to A's round-3 state (the same-lane reference tied by its choices, the whole record, a parting bisected) with B's no-second-reference rule: with the choices tied, the reference is the choices gate plus comparable checks, and "a wrong certificate breaks the promise; a wrong refusal costs mass". Corrected its own example (`side_at_infinity_order` is a magnitude and cannot turn between passing signs; the class survives on the rays' other rows, unobserved).
- **All three now state the same core** (choices and standings equal to the `f64` witness's; a turned choice a named non-empty flip; cells neither gate nor tie; a parting never a flip and named where it ends; a standing change a flip only when proven definite; the lanes' contradiction at one point a kernel defect; "the nominal's form", not "topology") **and each gave its recommendation as a function of M13b.** What is left between them: whether checks are compared too (which needs the same-lane replay, and refuses a drive whole where the box lane cannot decide or tie the nominal) or shape readings taken in a check scope are recorded as choices at their sites; and with it, a parting bisected or terminal.

No round 5 until M13b lands: each report's stated function is applied to its numbers first.

## Round 5 (dispatched 13:08 UTC to all three; statement `probe/briefs/fork-parted-path/round-5.md` at `35e33022c47`)

M13b landed at 13:05 (`probe/M13b-REPORT.md` on `boxfinish/probe-build-record` at `3cd35c15fb0`). Each stated function, applied by the orchestrator as a hypothesis the designers may correct:
- C's (adopt the same-lane reference if zero or a handful of certifying drives would be refused whole): the count is ZERO, so C's function says adopt.
- A's and B's (keep a same-lane reference only if a lane pair is a box-only decision that steers what is built): no pair is labelled so (four are one lane logging work the other does not run; one is unlabelled; `pcurve_chart_placement` is none of the three labels), so their functions say the `f64` witness on choices and standings.
- The functions do not meet, while **the two gates return the same class for every one of the 2,307 decided leaves measured**, and both certify the plate's leaf that today's gate refuses.

Shown to all three: the whole of M13b and M13's addendum; each other's round-4 replies; the orchestrator's reading above; **a correction** (the orchestrator had told all three that the extrude's undecided length is decided outside the funnel; the code reads it through `decide`, and which failing arm the 27,667 leaves are is being measured); and one new fact put as a question: of the 660 named flips, 440 have the witness's form by every reading the instrument takes and differ only in coordinates the enclosures carry.

Asked: the recommendation now; the strongest case the measurement leaves for the other answer; whether a turned choice on a leaf with the witness's form is this question or another; and, if they still differ, the split in two sentences Ev can choose between.

Round-5 replies (all three in by 13:10 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-5.md` at `e820b3ea3f9`): **all three moved; two now hold one comparison.**
- **A moved** from choices-only to **E6's gate as ratified**: the leaf's whole record, checks included, against the `f64` witness; no second run; a parting bisects and is named at the floor; the two lanes logging alike becomes a kernel rule held by a parity test over the driven witnesses. What moved it: the reference equals the witness wherever anything certifies (342 of 347), so a reference checks nothing once the lanes agree; and it took back "checks out" on the others' false-certificate argument (a crease only a check reads).
- **B moved** (departing from its own stated function, and saying so) to the **same-lane reference**, whole record, tied to the witness by its choices else the drive refuses whole; a parting bisects. Its reason: with the reference's cost measured at nothing, what decides is the direction of the unseen error, and leaving checks out can certify wrongly.
- **C moved** off the reference (its round-4 rule tested whether the reference costs certificates, not whether it buys any; it buys none) to **E6's comparison exactly**, with a parting refused at once and named. C adds a second question it calls Ev's: certify on the FORM a leaf builds, read off the finished body, since a finished-body check turned on all 220 crease flips and on none of the other 440.
- All three: the 440 form-preserving flips are a question of which decisions are choices at their sites (rows per predicate), not of the gate.

## Round 6 (dispatched 13:15 UTC to all three; statement `probe/briefs/fork-parted-path/round-6.md` at `e820b3ea3f9`)

Shown: each other's round-5 replies; a table of the three positions; and two corrections from the measurement lane (M13b section 7 at `efceb821b`): the extrude's 27,667 leaves are a `Zero` decided in the funnel inside the zero band, a definite failure with no certified mass below (so nothing was decided outside the funnel, and the orchestrator's earlier statement was wrong); and `extrusion_normal_component`'s 122 flips DO move the body across its sketch plane, through a frame neither the cell record nor any check holds, so the flips are 318 coordinates-only, 220 a crease, 122 a body on the other side of its plane with no cell or check differing. Asked: one comparison or the split; a parting bisected or refused at once; whether "same form" stands given the 122; and one paragraph of the E6 text each would have Ev ratify.

Round-6 replies (all three in by 13:15 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-6.md` at `a3a1db273b8`): **one answer on everything but a phrase.**
- **B moved** off the same-lane reference to E6's comparison as ratified (its error-direction argument was against leaving checks out, and nobody now does; its own tie would refuse the one measured lane difference whole, the same refusal the witness gate makes leaf by leaf). It keeps a parting bisecting.
- **A moved** from a parting bisecting to a parting refused at once (every measured parting exists at zero width, where no split helps).
- **C withdrew** "certify on form" as a gate: correction 2 measured the failure its proposal named as its risk (a record of cells and creases certifies 122 leaves whose body is across its sketch plane). It holds a parting refused at once.
- **All three:** E6's comparison stands (whole record against the `f64` witness, no second run); a turn is a named `FlipCrossing`, including a node that fails on a decided answer where the witness builds (the 27,667 degenerate extrusions: refused at once, not bisected); a difference with no turn is `Parted`, never a flip, named; lane parity is a kernel rule under a parity test; "same form" is closed as a gate; the 318 coordinate-only flips are rows per predicate.
- **The one phrase left:** a `Parted` leaf is refused at once (A, C) or bisects and is named at the floor (B).

## Round 7 (dispatched 13:19 UTC to all three; statement `probe/briefs/fork-parted-path/round-7.md` at `a3a1db273b8`)

The agreed list, the phrase with both arguments, and one question: which phrase each holds after reading the others, and whether a remaining difference should go to Ev or be ruled as a detail of the unit.

Round-7 replies (all three in by 13:16 UTC; raw on `boxfinish/briefs` `probe/briefs/fork-parted-path/<label>-round-7.md`): **agreed.** B moved to "refused at once" (the principle it rested on is not in E6's text, and the measurement gives bisecting nothing to work on); A and C held it. All three say the phrase is a detail of the unit and not Ev's, and all three confirm the agreed list. Reserve, from all three: if a parting that a narrower box removes is ever measured, that kind alone gets a bisect arm.

**Reconciliation ends with an agreed recommendation after seven rounds.** It changes E6's ratified text in three places (what a flip names, the new `Parted` refusal, the certified bullet's "topology"), so it goes to Ev on PR 7700, rewritten in place; the first version of that PR (certify on the build's record) was refuted by M13 and is withdrawn.

## Round 8 (2026-11-29): a parting that a narrower box removes is measured, with PR 7700 still unanswered

M19 and M19a (a probe lane; `probe/M19-REPORT.md` on `boxfinish/probe-side-reading`; summaries on `boxfinish/briefs` under `probe/briefs/fork-parted-path/` at `aca3f5601ac`): on a verb-built tilted cut, driven, a leaf of width 0.025 whose one earlier undecided ask is decided by other means completes with a record that parts from the witness's with no decision turned. The cause is an unlogged check (`check_unlogged`, ledger row F23, the side reader's winding) coming back undecided over the box: the ray is set aside, the next aim is read, and nothing reaches the leaf's log. Refused as today the box main certifies is lost; with a probe switch that bisects such a leaf every parted leaf certifies as two halves, 774 member builds equal the witness; with the side reader's fixed ray merged the parting does not occur on this document. Latent on main behind one margin.

This reaches the clause the three settled in round 7 ("refused at once, not bisected", with "if a parting that a narrower box removes is ever measured, that kind gets its own arm"). Ev was told on PR 7700 (23:5x UTC 11-28) to read any answer as not covering that clause until the body is updated.

**Round 8 dispatched 02:38 UTC** to all three (`round-8.md`): what the measurement is evidence of and where the defect starts; whether this leaf is "decided" in E6's sense; whether the clause stands, changes or goes, with the sentences PR 7700 should carry; what would have to be counted to know the class; whether the fixed ray changes the answer.

### Round 8 replies (all three in by 02:41 UTC 2026-11-29)

All three, independently: the measured leaf was never decided; the defect is the unlogged door discarding an undecided outcome that steers, and ledger row F23's "can never escalate" is false over a box; "decided" must mean no steering reading came back undecided, logged or not; the fixed ray removes this instance only; a sweep of the doors by ledger row prices the class.

- **A:** the clause stands. `unlogged` keeps verdicts off the log and FORWARDS escalations to the enclosing frame, so such a leaf bisects by E6's existing rule before its record is compared; ship the gate and the door together, or `Parted` bisects in the interim.
- **B:** the clause stands, re-worded to state what decided means; the same forwarding; until the repair, refusing a parted leaf at once is a wrong refusal and never a false certificate.
- **C (moved from round 7):** the clause changes. The door keeps a NOTE on the node, separate from the escalation log; `classify_replay` consults it only on a parting and bisects if one sits at or before the first differing node; a leaf whose record equals the witness's certifies whatever the notes say; until that exists a parted leaf bisects.

**Split on the remedy** (forwarding against a note consulted on a parting: they differ on a leaf with an undecided unlogged reading whose record equals the witness's), and on the interim rule. **Round 9 dispatched 02:44 UTC** (`round-9.md` at `9ec9bdea10e`), each shown the other two. A count is being taken for it (M20: undecided outcomes inside the door per ledger row over the driven documents; how many certified leaves hold one; each remedy as a probe switch).

### Round 9 replies (all three in by 02:46 UTC 2026-11-29): agreed on the rule, one point left on exemptions

- **All three: forwarding is the rule.** C moved: E6's first condition is "every predicate definite", not "every logged predicate"; a note would certify a leaf in which an undecided reading steered without the record showing it, and the record cannot be trusted to show it since the door exists to keep things off it. A and B: a certified leaf claims every point's branch, which an equal record does not show. The clause "a decided leaf that parts is refused at once" stands, with "decided" defined.
- **All three: the gate and the door ship together.** If they must be separated, A and B have a parted leaf bisect in the interim (B moved from refusing at once); C would have the gate wait.
- **Left, on a reading no box can decide:** A: a second door whose outcome cannot be undecided (a pick or a tie), admitted only where its ledger row argues the caller's result and everything logged afterwards are the same either way; a tie that does steer is re-posed. B: an exemption only where every outcome leads to the same record, argued by the row and checked by replaying at both outcomes; no new type. C: an exempt row leaves a NOTE in place of the escalation it withholds, and a parted leaf with a note at or before the first differing node bisects, so a wrong exemption is never silent; exemption is for a reading undecided at zero width too. C expects exemptions to be needed (the least-band asks counted in M19 on documents that certify) and says the count decides whether its clause is needed at all.
- **Asked of the measurement (M20, added):** per ledger row whether the undecided outcome occurs at zero width too; certified leaves that end at the budget under forwarding, and surviving certified mass; `choose` ties per site with whether anything logged follows the pick; member replays of today's certified leaves that hold a dropped outcome.

No round 10 until M20 is in. PR 7700's body is updated once, after it.
- 2026-11-29 06:32 UTC: **Round 10 dispatched** to A, B and C (same sessions), brief `probe/briefs/fork-parted-path/round-10.md` on `boxfinish/briefs` at `5f7920bbf51`. Shown: each other's round-9 replies, and M20 in three notes (the interim counts; why a certified leaf holding an undecided unlogged check has the witness's record; the corrected counts, the traced fallback, and plain forwarding changing no leaf verdict for F23 or F31). Four questions: whether a leaf is decided when an abandoned attempt's reading was undecided and the question was answered by a decided reading logged as the witness logged it; what the difference between the tilted cut's parted leaf and the tour's certified one is; each of F23, F31 (discarded cast; true tie), F41, F43 under the designer's rule; whether its round-9 position stands. The node-reaching switch runs are still out (due about 09:00); a designer whose answer waits on them says which number decides it.
- 2026-11-29 06:37 UTC: **Round 10 back from all three within four minutes (06:33 to 06:34), and all three MOVED to one position** (replies: `probe/briefs/fork-parted-path/{A,B,C}-round-10.md` on `boxfinish/briefs` at `fc7fab41d4e`).
  - **Agreed by all three:** the measured leaf IS decided. A reader that answers one question by any of several sufficient readings (an aimed ray, another aim, the walk's volume verdict) owns its attempts; an attempt abandoned on an undecided reading is the attempt's, not the node's. "Could steer the build" means could change an answer the node uses. The tilted cut and the tour are the same build; the cut's record parts because it holds the ROUTE (the answering aim's ray steps), which is the wrong thing to record. Repair at the reader: its attempts' steps stay off the record, the answer is recorded once (`side_read`), and an undecided reading reaches the node only when the question ends unanswered. Forwarding to the node is withdrawn by all three (it would bisect nearly every certified tour leaf for nothing, and without end on F41). F31's true tie is exempt (either copy is the same point; undecided at zero width too); F41's undecided bound is its assertion's report (E10); F43 fails the node and bisects as today. A decided leaf whose record parts with no decision turned is `Parted`, refused at once.
  - **What moved each:** A: the round-9 soundness argument ("points may take the other branch") holds only where the other branch builds something else. B: the trace shows the steering was route inside a reader whose answer is decided; its round-4 point returns. C: the nominal is never in band at F23 and the question is answered definitely every time; its round-3 point returns.
  - **Residual differences, small:** B keeps "the door forwards to its caller's scope" (the measured plain forwarding) where A and C write no forwarding in `unlogged` at all; B's reply calls plain forwarding right though the measurement shows it costing the clearance drives their certified mass on F41, which B also says stays the assertion's: to be put to B. A wants each ledger row to state which of four kinds its undecided outcome is (abandons a sufficient attempt; picks among equivalent forms; feeds a report; fails the node); C wants a sweep of every reader that tries alternatives in turn.
  - **Asked of the measurement by all three:** the tilted cut with the cast's steps off the record (expected: certifies at 0.025 unsplit, member replays equal, no other certified leaf changes class); the node-reaching switch (expected: the tour's certified mass collapses); per F31 site whether `Err` and `Zero` share an arm. Sent to the probe lane at 06:37 as the "answer only" switch.
  - **Next:** round 11 with those runs, for one text. PR 7700's body is updated once, after it: the question to Ev changes from what a parted leaf's verdict is to what a record holds and what "decided" means.
- 2026-12-05 18:58 UTC — **Round 11 dispatched** to A, B and C (the same three sessions), one text: `probe/briefs/fork-parted-path/round-11.md` at `81a815b7b43` on `boxfinish/briefs`.
  - **Shown:** each other's round-10 replies; the three answer-only notes (the tilted cut: certifies whole at 0.025 and 0.05, 1.7148 → 5.9570 of 6, parted 41 → 0, 300 of 300 members; the tour: 1,026 of 1,026 leaves keep their class; the corpus: 32,914 of 32,914, 630 record-diff lines all a turned sign of the same predicate at the same step); no decided leaf parts with no decision turned in any population measured.
  - **Put to them:** Ev's question on PR 7700 (11-29), verbatim ("if Parted is always indicative of a kernel defect, should it be a panic?"); a second reader of the same shape (`Foot::on_carrier`'s gap escalation left on a node that answers `Off`, and `drive::classify_replay` reading the first escalation of a built node as the leaf's reason); plain forwarding's measured cost on F41 against the reply that calls it right; the sweep's unit of account (ledger rows, or readers that try in turn); one text for PR 7700 and E6.
- 2026-12-05 19:00 UTC — **Round 11 back (all three within three minutes): agreed on everything but what `Parted` is.**
  - **Agreed:** an escalation on a built node's log means a question ended unanswered; the driver's first-escalation rule stays and the readers change (a reader that went on to answer withdraws its attempts' escalations, the answering attempt's included; `Foot::on_carrier` is a reader not doing it). The unit of account is the reader, made recognisable by one `k_stats` door (each attempt in its own frame, the answer recorded once) with a lint or census of catches outside it; the ledger rows stay for unlogged readings that are not attempts. B withdrew plain forwarding: no door forwards. Three causes of a parting remain after the repair: lane parity, an unconverted reader, an unmarked pruning step that hands pairs to logged decisions.
  - **Split on Ev's question:** A: `[failure.taxonomy]` row 4, `unreachable!`, landing after the first two causes are closed (typed `Parted` until then). B and C: row 5, a debug assertion, and a typed `Parted` refusal in release. C adds that the third cause is reachable by a correct build as the kernel stands (unmeasured), in which case `Parted` is input-reachable and only the refusal stays.
  - **Text:** the three texts now differ only in the `Parted` clause and in whether E6 lists the four kinds of exempt ledger row (B: yes; C: the ledger's preamble; A: omits them).
  - **Round 12 dispatched** at once to the same three (`round-12.md` at `efdcbc7926f` on `boxfinish/briefs`): the split and each side's argument; the third cause; the text. **M20-pruning commissioned** from the probe lane ahead of M22: a sliding-body document posed so a face pair is examined in one run and pruned in the other with the pair definitely apart; does a decided leaf part.
- 2026-12-05 19:05 UTC — **Round 12 back; B moved to A's side; round 13 out with the taxonomy's provenance.**
  - **Agreed by all three now:** the pair walk's examined-and-apart pairs are a route on the record, a defect in the final state, removed by the walk going through the same door; the four exempt kinds live in the ledger's preamble, not E6; while a known cause is open a parted leaf is a typed `Parted`.
  - **A and B:** final state `unreachable!` in release too, by `[failure.taxonomy]`'s "a load-bearing check panics in release" clause (A raised it; B moved on "rows 4 and 5 split on re-derivation, not on cost"); typed `Parted` until parity is tested and every reader is through the door. **C held:** a debug assertion for good and the typed refusal in release (a parting exists only in a comparison; a drive drops nothing). C did not address the load-bearing clause and no designer could read provenance (shallow checkouts).
  - **Provenance, read by the orchestrator on a full clone:** both clauses come from `d1a09912471` (2026-10-19), PR 5411 ("D9: the kernel panics on kernel bugs and only on them; no input should lead to a known panic"), where Ev asked in their own words why typed refusals of kernel bugs should not be panics; the proposed typed row was withdrawn and the load-bearing clause added. Given to all three in round 13 (`round-13.md` at `f91933b9f7c` on `boxfinish/briefs`) as a fact about ratified text, with three questions: is the drive's comparison load-bearing in that sense; what must be checked before typed becomes `unreachable!`; the one text.
