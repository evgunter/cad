---
id: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
kind: issue
title: a Dual (Replay) finish runs tier 2 only, so it admits a body the f64 finish of the same structure refuses, and a consumer can be asked to build on it
status: closed
opened: 2026-11-30
priority: P1
cost: H
branch: boxfinish/replay-switch
pr: 9610
closed: 2026-12-20
---


## Finding

Measured by STRUT's support-identity probe (2026-11-30, origin/main
`ba7956ba81`), while weighing
`blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another` (PR 7924; `docs/doc-ledger/strut-leaves-the-tracker.md`):

- `topo::test_support::brick` 2³, `split_edge` at the midpoint of the
  top-front rim, then `topo::finish`:
  - **f64**: refused, `JoinableVertexAtRest { vertex: 9v1 }`. This is
    tier 3 check 11, raised from `validate.rs` `joinable_at_rest_errors`
    through `boolean::edge_join::joinable_at_rest`.
  - **Dual64**: `Ok`, as a Replay. The Dual `AtRestPolicy`
    (`crates/topo/src/props.rs`, `impl AtRestPolicy for geom_core::Dual<T>`)
    finishes on tier 2 only, so check 11 never runs.
- `sweep::blend::fillet_edges` on the Dual body, both halves, r = 0.25:
  `Ok`, with `joined_blends = [(12v1, [9v1, 13v1])]`. The blend's
  open-chain joint carve runs on a body that no certifying lane could
  hand it. No test anywhere reaches a non-empty `joined_blends`.
  STRUT (`strut/blend-support-is-its-surface-record`) deletes the
  joint carve and `joined_blends`: the same request now refuses typed at
  the open door, `UnsupportedChain` with `junction::JUNCTION_PINCH`, so
  the blend no longer builds on this body, but the Replay finish that
  admits it is unchanged.

DUAL-DESIGN DL3 says a Replay is the derivative of a construction a
certifying lane finished, but nothing ties a Dual `finish` to an f64
`finish` of the same structure. Whatever tier 3 checks (maximal edges
today, maximal faces if STRUT's open `[ev]` question lands that way) is
therefore not true of Dual bodies, and consumer code can grow branches
whose only input is such a body.

Design question: should Replay carry proof of the certifying lane's
rest, should the cheap structural checks (check 11, and any
maximal-faces check) run at every scalar, or is the tier-2-only Replay
right and consumers must not rely on tier 3 at Dual? Check DL3's
provenance before answering.

Signed: (STRUT orchestrator)

## Weighed (2026-12-05): the finish is right; the hole is test code

Two designers, one round. Both correct this row's premise.

- **Production ties a dual body to a base-scalar finish.** `editor_core::evaluate_recorded` is a dual's only evaluation door (`evaluate` is bounded on `OwnRecord`, which no dual meets). It refuses a record of another document, version, tolerance or options (`RecordMispaired`) and every node the record built no value at (`RecordRefused`). `scripts/gates/dual-doors-only-through-the-record.sh` holds that no other production code names a concrete dual. `Replay`'s doc ("A tier-3 premise at a dual") states the contract.
- **The reproduction is test code:** a raw Euler operation (`split_edge`, which skips the join every finishing door ends with), then `finish::<Dual64>` with no record. The gate does not read test code. A brick built inside out (`NegativeVolume` at `f64`) and a brick at z = 1e30 (`OutsideSessionBox`) finish at `Dual64` the same way.
- **This is the question ONECOPY's ruling row parks on:** `work/onecopy/should-topos-dual-doors-take-tier-3-evidence-by-type.md`.

**The agreed final state.** The dual finish keeps running tier 2 alone. A finished body at a dual is one whose value channel is a body its build of record finished; tier 3's facts are inherited through the record, never derived at the dual. No witness by type. Test code holds a finished dual body only through one test-support door that finishes the same construction at the base scalar first and requires it to finish and to agree on value bits, and the gate reads test code with that door as its home. DESIGN `[scalars]` and `[topology.tiers]`, DUAL-DESIGN DL3 and `topo`'s tiers page say so; DL3 states the per-node refusal PR 6735 added.

**Rejected:** a record witness handed to the dual finish (the per-node anchor Ev declined on PR 5689, with holes inside a Boolean's intermediates); running the tier-3 checks a dual can decide (a third meaning of "finished", restating the record on the same bits); each consumer re-checking its premise; finishing the value projection at the base scalar.

**Measurements out (M23, probe lane 3):** every dual body the record-bound path builds, compared with its record (entity keys per arena, value bits, and structural tier 3); every direct dual test fixture finished at `f64`. A difference on the record-bound path is a determinism break at the door that made it, filed as that door's defect, and the comparison becomes a standing corpus test; it does not reopen the finish.

**The unit, once Ev answers:** a generic-fixture trait in `topo::test_support` and the paired door; the gate's reading of test code; `joinable_at_rest_errors`' stale doc ("the dual result gate asks it too"); `Replay`'s first line and the `finish` module doc. Separate row: a move at a dual asks the session box (`Replay::moved_by`) though the dual finish asks none of tier 3.

## After Ev's reply (2026-12-05) and two more rounds

Ev doubted the definition ("usually the dual just doesn't belong
there at all"). Both designers then withdrew it. Agreed by both: a
dual body is not finished; no `finish`, no `FinishedBody` and no tier
exist at a dual; a door takes its operand, which at a dual claims no
standing; what a door needs at a dual is that its base point lies in
the door's domain, a fact about the record's body.

Split, put to Ev on PR 8350: what a dual run keeps between steps. A
dual body (base point and tangent together), with the record read for
one fact per step; or a tangent held with the record's finished body,
each step lifting, running the same generic door and lowering onto
the record's result with a bit comparison. The re-wordings of DESIGN
`[scalars]` and `[topology.tiers]`, DL3 and `topo`'s tiers page that
this PR first carried are withdrawn; the text follows Ev's answer.
The designers' replies are on `boxfinish/briefs` under
`probe/briefs/fork-replay-finish/`. (BOXFINISH orchestrator)

## After Ev's second reply (2026-12-06): one state, on a condition

Ev: decision 1 yes ("duals should never have been considered
finished"). On decision 2 Ev did not yet see the difference, and said
what the remarks on PR 5689 meant: a dual body whose original is
"over there", by a pointer that could drift, is not good; one way of
bundling a dual with its base into a typed object, correctly matched
by construction and only produced there, is good.

Round 4 put both states in those terms. Both designers now recommend
the tangent bundled with the record's own finished body, produced
only at the end of a step of the record-bound dual run (the step
lifts its operands, runs the same generic door, lowers onto the
record's result with a bit comparison that refuses by step). It is
matched by a check at the one place it is produced, not by
construction alone; the state that would be by construction
throughout (the step gates the base it just computed) is named and
rejected by one designer, and is with the other in round 5. The
recommendation is conditional on M27 (lift and lower over every step
of the dual corpus; `probe/briefs/M27-lift-lower.md` on
`boxfinish/briefs`), with the dual body and its three guards as the
fallback. (BOXFINISH orchestrator)

## Rounds 5 to 12 (2026-12-06): from a re-run with a check, through a tape, to Ev's own construction

Every round's brief and reply is on `boxfinish/briefs` under
`probe/briefs/fork-replay-finish/`; the log (`work/boxfinish/log.md`,
2026-12-06) has each as it came.

- **Rounds 5 and 6.** Both designers held the tangent bundle with a
  dual re-run of each step and a comparison where the step's values are
  lowered onto the record's, and signed one text for it.
- **Ev (00:19, 00:31).** "duals should never have been considered
  finished"; one way of bundling a dual with its base, matched by
  construction and produced only there; and of the re-run: "why can't
  it be made correct by construction and needs a check?"
- **Rounds 7 to 10.** A tangent needs a step's intermediate values and
  the record keeps only a step's result, so they are recomputed and
  compared, or kept. Kept is a tape: the sensitivity request's own
  gated `f64` build writes each step's operations down and the tangents
  are pushed through, nothing executed twice and nothing compared.
  Agreed at round 10 under a 2 GB bound on the largest step's tape.
  Both designers and the orchestrator took "made in the gated run
  itself" to be ruled out by Ev.
- **Ev (00:55).** It was not: "a thing that makes a DualWithBase =
  (d,b), and then there's certify_base_of_dual_with_base which returns
  a DualWithCertifiedBase (d, certify(b)) … a control flow that doesn't
  count a dual as certified but is correct by construction and doesn't
  recompute anything".
- **Rounds 11 and 12.** Both: that is a real final state. One gated
  build at a scalar that carries derivative information beside a base;
  every gate, decision and certificate reads the base; no second
  execution, no check. They moved toward each other on its shape: the
  kernel's scalar is `Copy`, so derivatives carried inside a number are
  a count fixed at compile time; held beside the body in a table keyed
  by an identity each number carries, they are any n, and the finished
  body holds no derivative, which is Ev's `(d, certify(b))` as a type.
  The re-run with its check is last for both. DL1's "A Dual never
  certifies — permanently" is re-worded under any of these: a
  derivative is never counted as certified; a base carried beside one
  may be.
- **Open at round 13:** the one rule both sign; whether how a step's
  rows are filled is Ev's or the unit's. Probe 3 is reading whether a
  scalar that carries a payload can hold certificates through
  `Real::Carries`, which certificate fields are scalar-typed, and the
  distribution of n.

## Rounds 13 to 15 (2026-12-06): one rule, one text

- **Round 13:** each signed the other's rule; how a step's rows are
  filled is the unit's. The state and DL1's sentence went to Ev as two
  yes/no questions (PR 8350's body).
- **Round 14:** both signed the rule and the sentence as put. The
  `Dual` compile-fail pins go with the type they name; today's
  `Dual<T>` leaves the tree as a scalar under the state, its
  derivative rules moving into the recording scalar; nothing in
  `memories/` or `docs/prompts/` is made false.
- **Round 15:** one text for DL1, DL2 (struck), DL3, DESIGN
  `[scalars]` and `[topology.tiers]`, assembled at
  `probe/briefs/fork-replay-finish/state-1-text.md` on
  `boxfinish/briefs`, with which sentences survive under each
  fallback. It goes into this PR's diff on Ev's yes and probe 3's
  answer (whether a payload-carrying scalar can hold certificates
  through `Real::Carries`; the memory and time numbers), and not
  before.

## Rounds 16 to 18 (2026-12-06): the counts move the lean to a fixed count inside each number

- **The counts** (probe 3, `probe/briefs/M27-Q6-report.md` on
  `boxfinish/briefs`): over the dual corpus a build does about 2,600
  arithmetic operations for each number it keeps (649 M against
  316,574 over 124 runs; the largest step 29.7 M operations; the
  largest document 104 M against 65,738).
- **Round 16:** both, the counts end both earlier thresholds. A holds
  the state if a step's tape is dropped at the step's end. B: to drop
  it the build must LIST the numbers the step's result keeps, and
  nothing in the tree lists a body's numbers; B moves toward the first
  fallback.
- **Round 17:** A concedes the listing point (`Real: Copy`, so a
  number cannot release its row; registering at every mint door is the
  hand-kept visitor both counted against a parallel table) and moves
  its lean to the first fallback. Numbers that enter from concrete
  `f64` code and are then stored separate neither state: today's dual
  refuses typed there, and the hole belongs to one gated build at any
  scalar that also runs the certifying code. One point for the state,
  B's: a number with no identity has no row by construction, where
  under the fallback a re-entry door that forgets to set a poison
  derivative reads as zero.
- **Round 18:** signed by both. The state's condition: "memory and
  time hold: the build can list the numbers a step's result keeps, so
  that each step's working rows or tape are dropped at the step's end;
  with that, the largest single step's transient memory is at most
  2 GB; and the build with its rows filled takes no longer, summed
  over the tour and the dual corpus at each document's own n, than one
  plain `f64` record plus n dual runs." What the probe must report, in
  the order that decides: whether a payload-carrying scalar can hold
  the gates' certificates; numbers entering from outside the generic
  scalar (which make stored numbers, and what today's dual does at
  each); whether a node value's numbers can be listed; today's dual
  time against `f64`; the distribution of n; which certificate fields
  hold scalar-typed numbers; bytes per tape entry.
- **What Ev is asked now:** the rule (one gated build, gates on base
  values, the derivatives kept in the first of the three places that
  holds) and DL1's sentence in the part that holds under the state and
  the first fallback. The state is called by the probe.

## Rounds 19 and 20 (2026-12-06): the probe's interim calls the table out, and both hold Ev's sketch

Briefs and replies: `probe/briefs/fork-replay-finish/round-19.md`,
`round-20.md`, `{A,B}-round-19.md`, `{A,B}-round-20.md` on
`boxfinish/briefs`; the probe's interim is `probe/briefs/M27-interim-2.md`.

- **The interim (probe 3, measured unless marked).** The certifying
  bounds require `Value = Self` (`CertifiedEnclosure`, `Certifies`), and
  `Dual::Value = T`: a number carrying derivatives certifies by type
  only if the derivatives are inside what the gate certifies. `Real:
  Copy`, so only a fixed count K. A dual run costs 0.47 of a gated
  `f64` build over 124 runs (the gate is 55% of an `f64` build). n, the
  toleranced axes a request seeds, is 0 in 95 of 124 runs and at most
  3 (3 on the tour's plate).
- **Round 19.** Both: the state (a table beside the body) is out on
  TIME, not on listing or type: its recording floor is at least 2.86
  `f64` builds on counters alone, against a request's 1 + 0.47 n today
  (2.41 at n = 3). Both: the first fallback's condition ("a payload
  scalar can certify") was asked the wrong way. They split on the form.
  A: certificates hold base numbers (`T::Value`), each certifying site
  strips where it mints, and DL1 gains "a base certifies wherever it is
  carried". B: the finish projects the body to its base scalar and runs
  the base scalar's gate on that; the finished type is the certified
  base body with the derivative-carrying body beside it; all eight
  denials and DL1 stand.
- **Round 20.** A withdrew its form: needing no body map is a cost,
  not a property of the final state, and B's keeps certification closed
  to a dual by type, applies "finished" to an `f64` body only (Ev's
  ruling taken literally), and derives the second copy of the base at
  one place. B held. One state.
- **The state both hold.** One build at a scalar carrying a fixed
  count K of derivatives inside each number (K = 4 covers every
  document measured). Each finish, inner finishes included, takes the
  body's base values out as a body at the base scalar and gates that
  exactly as any base-scalar body. What is kept is the pair, made only
  by the finish: the certified base body, and the derivative-carrying
  body it was copied from, never itself finished. A door computes on
  the carried body and leans on the base for its domain conditions.
  DL1 stays as on main; DL3's "a Dual evaluation does not run certified
  gates" becomes false and is re-worded in the text unit.
- **What calls it (probe 3, re-ordered).** Whether a body's stored
  numbers can be mapped `T → T::Value` in one place, generated or by
  hand; a timed K = 4 build with its projection and base gate against
  the summed baseline of documents with n ≥ 1. If either fails, what
  stands is today's shape (a dual body between steps, bound to its
  record, with round 3's guards): the signed last fallback's lift needs
  the same body map. Certificate fields (item 6) stop mattering, since
  the gate only ever sees base-scalar bodies.
- **Ev (PR 8350, 2026-12-06 03:31Z)** asked what "fallback" meant, why
  the tape was dropped, what each state looks like, why a compile-time
  count comes up and which recomputes less. Answered on the PR from the
  ground up, and the body rewritten around that answer; nothing new is
  asked of Ev, and the DL1 question is withdrawn.

## Rounds 21 to 28 (2026-12-06): the probe answers, the words are signed, and two things my own sweep found

Every brief and reply is under `probe/briefs/fork-replay-finish/` on
`boxfinish/briefs`.

- **The probe (M27).** A body's stored numbers map to their base
  values by generated code, with one exception (an edge's own
  certificate, which the copied-out edge re-earns at the gate). The
  cost bound, in both cases, over the 29 corpus runs with a parameter:
  with no plain build in hand, the new arrangement is at most 0.78 of
  today's request (0.46 on the tour's plate); with a plain build in
  hand it is about 2.2 times today's (273 ms against 123 ms; 1.2 plain
  builds against 0.54), because the copied-out base is gated though
  the caller's build already holds a gated body. No production caller
  hands a plain build today: `sensitivities` has none outside tests,
  and the tour's three `stackup()` calls pass none. A dual build's base
  body is the plain build's body bit for bit over 6,175 bodies, so in
  that case the second gate re-derives what the caller holds; reusing
  it is the pairing by comparison that Ev designed away, and both
  designers hold that a request reuses no plain build.
- **Ev (PR 8350, 04:52Z and 05:39Z).** Bodies without derivatives stay
  (they are the plain build). Told that a request with a plain build
  in hand could cost more than today, about 1.1 to 1.5 plain builds:
  "that seems pretty reasonable even if it does come out on the slower
  side".
- **Rounds 21 to 24: one text.** Time leaves the rule as a condition:
  the cost is measured with the unit and reported. The designers
  crossed twice on wording (each signing the other's last text), so
  round 23 fixed one text as the base by a drawn byte (126) and round
  24 handed both one merged text. Settled against the tree on the way:
  only "a count fixed when the kernel is compiled" is ratified (one
  compiled count or several is the unit's); no certificate is copied
  from the dual body (each is earned at the base, or read from a
  finished base operand where its support is bit-identical); the pair
  can be a door's operand; an edge that fails certification is refused
  at its node's finish; DL5.3's sentences naming a separate base
  evaluation move; a request reads an evaluation built at a dual and
  builds one otherwise. Two sentences were found false on reading
  their source and replaced (a certificate list nobody could show
  complete; a "poison" sentence that was not E9's). In place of a
  cost threshold in the rule, the orchestrator undertakes: a measured
  cost worse than the 1.1 to 1.5 plain builds Ev was told goes back to
  Ev before the unit merges.
- **Round 25: the state had a hole.** Found by the orchestrator's
  sweep of the design pages for "base build", and confirmed by both
  designers independently: a base-scalar build admits a proposed
  number (a searched crossing) at its door, by a check its finish does
  not repeat, and a dual's storing side runs no check because another
  build made the finding. With one build it would be made nowhere.
  Traced by both: the edge certificate at attach, fitted pcurve rows,
  the offset fit's certificate and the census are repeated by the base
  finish; the shell, the offset fit, the marches, a measure's
  quadrature and a spline face's stored crossing refuse at a dual; the
  admission is the one found that is neither.
- **Round 26: the repair, signed by both.** In a dual build every
  finding the base scalar's build makes is made once, by the base
  scalar's own code on base-scalar data, in the same build: at a
  finish on the body copied out, at a door on the value channel the
  door holds; where that cannot be run, the door refuses at a dual. No
  number carrying a derivative enters checking code. It rewords DL5.3's
  "on the dual's value as well as its tangent" (commit `3d72a7fb212`,
  PR 7719), so Ev is asked. Checked by the orchestrator:
  `Real::certified` has one caller outside `Sym`'s forwarding
  (`row_at_rest`, a finish's pcurve pass); `decide_admit`'s callers
  are the storing door's admitting side and the spline-face box admit.
- **Rounds 27 and 28: ERROR-DESIGN ratifies the opposite.** Also from
  the orchestrator's sweep: E4 ("one seed per parameter … n
  independent passes"; "Not in v1: reverse mode; vector-forward") and
  E11 item 4 ("No reverse-mode AD, no vector-forward duals"). Several
  slots per number is vector-forward. Both designers: it is reversed.
  One: as a performance choice, since the state holds at one slot with
  n gated builds, about a plain build each. The other: several slots
  are what lets one build be both the gated body and the source of
  every derivative. Both are true of the text; the merged words state
  the fact and Ev is told both halves. E5's `nominal` and E1's "dual
  passes" are re-worded with them. A grep of ERROR-DESIGN for "pass",
  "seed", "f64 build", "f64 run" and "base build" finds nothing else.
- **For the unit's row.** A census of every per-scalar door whose dual
  side does less than its certifying side (the probe is taking it);
  whether a `Proposal` and a `Span` at a dual can be handed to the
  base side on the value channel, since otherwise every searched
  crossing refuses at a dual until that is built, a regression against
  today; `Bounded::Lifted` loses its maker; `stackup.rs`'s chamber
  verdict is tied to a separate `f64` evaluation and must re-bind;
  `sensitivities` loses `of_record`; the cost measured against both of
  today's cases, with the undertaking above.

## Decided (Ev, PR 8350, 2026-12-06): one checked build carries every derivative

Ev on the signed text: "looks good!". The design is DUAL-DESIGN DL1 to
DL3, ERROR-DESIGN E4 and geom-core's DL5.2 and DL5.3 as this PR leaves
them. This row is now the work: no body at a dual is finished; each
finish in a dual build copies the base values out as a body at the
base scalar and gates that; a sensitivity request is one such build
with a derivative slot per parameter, up to a compiled count. Re-priced
hard; it will be cut into units before dispatch, each landing with
main green.

What the build must hold, beyond the design pages (evidence under
`probe/briefs/` on `boxfinish/briefs`: `probe3-bound-both-cases.md`,
`probe3-dual-side-census.md`, `probe3-dual-side-census-appendix.md`;
the probe's own table is `probe/m27/dual-side-census.md` on
`boxfinish/probe-3`):

- **The door-time finding.** The storing door (`Place::stored`, one
  entry, three callers: a split's section vertex, a placed crossing
  in the boolean's reduce, a traced profile step) admits at a dual by
  the base scalar's side on the value channel. The carrier, the
  surface and the upper speed bound have a value view; the proposal,
  its reach and the span are plain fields of the scalar and need one.
  A finish re-derives "on the carrier" and "on the surface" for a
  crossing that became a vertex with an edge on the crossed surface;
  it does not re-derive the admission's reach, so the reach a dual
  keeps is the one the base side states when it admits
  (`Bounded::Lifted` loses its maker).
- **A lane that answers `None` at a dual where its caller proceeds.**
  The piece sort reads shell roles through the quadrature lane; at a
  dual an undecided shell moves nothing, and the copied-out base is
  then refused by its gate where a plain build completes. The sort's
  reading runs on the value channel. The census's other such arms
  refuse typed at a dual (nine lanes) or are repeated by the finish;
  interference localization at a dual is a report detail and gates
  nothing.
- **The request.** `stackup.rs`'s chamber verdict is tied to a
  separate `f64` evaluation today and re-binds to the build's own
  base; `sensitivities` loses `of_record`; the at-rest report a
  product shows is today the `f64` evaluation's.
- **Cost, with an undertaking to Ev.** Measured ahead by the probe: at
  most 0.78 of today's request with no plain build in hand, about 2.2
  times today's with one (1.2 plain builds). The unit measures both
  cases on the corpus and the tour; worse than 1.1 to 1.5 plain builds
  goes back to Ev before it merges.
- **Claims for its review that the probe read and did not trace**: a
  refused section verdict's consumer past the section-pair certifier;
  that every traced profile step is admitted in the profile's `f64`
  first pass; that the on-surface sampling of an edge's
  re-certification reaches the exact end parameter at every arm.
- **Rides with it**:
  `a-move-at-a-dual-asks-the-session-box-where-the-dual-finish-asks-none-of-tier-3`
  (a move at a dual asks nothing once the base's own finish asks the
  session box). ONECOPY's parked ruling
  `should-topos-dual-doors-take-tier-3-evidence-by-type` asks a
  question this state removes (there is no record-bound gate to hold
  the contract); a note is on ONECOPY's log.

## The cut (2026-12-06): six units, and this row is the switch

Both designers who signed the text were asked for a cut, independently, and gave the same one in substance (`probe/briefs/fork-replay-finish/build-cut-opus.md`, `build-cut-fable.md` on `boxfinish/briefs`). Decided:

1. `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map` (H): the copy-out map. Starts now.
2. `a-duals-tangent-holds-a-compiled-count-of-slots` (H): several slots. Starts now, beside 1: it reshapes only the scalar.
3. `the-storing-door-admits-at-a-dual-on-the-value-channel` (M): after 1 (its value views use the map's mechanism).
4. `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (M): after 1 unless its opening note shows today's views reach what the quadrature reads.
5. **This row, the switch** (H): no body at a dual is finished. `AtRestPolicy for Dual`'s finished and leaf types are the pair (the base's finished body or leaf, with the dual body beside it); `finish`, `finish_assembled`, `leaf` and `take` copy out by unit 1 and run the base scalar's own; the at-rest census and flush at a dual read the base; a move keeps the base's verdict and asks nothing more (the riding row). After 1, 3 and 4: without 3 an admission is made only by the record, without 4 a dual build refuses where a plain build completes. **The record stays through this unit**, so every refusal of a dual build's own gate is compared with the record's, node for node, over the whole dual corpus: the strongest test this design will have, and free only in this window. Deleted here: `Replay` as a dual's finished type and its "tier-3 premise at a dual" doc; the dual policy's tier-2 finish; the session-box ask in a dual's move. Its review tries to falsify: the row's reproduction and the designers' two (the split brick, the inside-out brick, the far brick) refuse at `Dual64`; no corpus document refuses at a dual where `f64` completes or completes where `f64` refuses; every inner finish copies out (the finish count of a dual build equals the plain build's), at an `Interval` base too, where it is a leaf and the taker finishes; no reader of a finished body reads a verdict, fact or certificate off the dual body. It owes: the gate's and the copy-out's share of a dual build at one slot, the first point where the undertaking's shape is measurable; the list of test fixtures that now refuse (53 files call doors at a dual directly). **Tier**: letter H; dual review: it is the finished type at a scalar, the type every door takes.
6. `a-sensitivity-request-is-one-gated-build-and-the-record-goes` (H): after this row and 2. Between the switch and it, a request pays the gate per parameter on top of the record, so 2 is ready before the switch merges.

Where the two cuts differed, and what I took: the door's value views ride the door's unit, not the map's (the map is already the largest unit) and not a unit of their own; the door and the request take two reviewers (a soundness door; published surface), the sort one. Each unit's PR names the design-page sentences it makes true; none makes a true sentence false.

**The window's cost, known in advance** (a designer's addendum, `probe/briefs/fork-replay-finish/build-cut-fable-addendum.md`; computed from the probe's sums, not measured). Today's driver runs the record, one unseeded dual base and n seeded passes, and a seeded pass costs 57 to 100% of the base. Once the switch lands, each of those n + 1 dual runs also gates its copied-out bases, and the gate is about three quarters of a plain build: a request costs roughly n + 2 plain builds in the window, against 1.3 to 2 today. Only sensitivity tests and the tour's three stack-up calls pay it; no production caller exists. So: the slots are MERGED and the request unit WRITTEN before the switch merges, and the switch's review is told this figure, so a slow sensitivity suite in the window is read as expected and not repaired inside the switch.

## From the body-scalar-map unit (2026-12-12), for the switch

- **Cost, measured ahead (2026-12-06), test profile, one rayon thread.** A local hook on `evaluate_recorded` covered the 28 dual test files plus editor-core's lib rows, 671 record builds. It is not in the tree, so nothing here can guard the number; the switch can measure it, because it is the first unit whose dual build runs the copy and the gate.
  - 5.25 finishes per build, inner finishes counted (max 43, the `die` document's Interval record; 28 at `f64`).
  - Copy-out: mean 5.2 ms per body (24.8 edges), about 0.11 of a plain build per dual build. Edge certification is most of it.
  - A plain build spends 0.37 of its time in its own finishes.
  - So a dual build at one slot ≈ dual arithmetic 0.47 (the probe's) + copy-out 0.11 + base gates 0.37 ≈ 0.95 of a plain build, with the record still beside it until the request unit. Measure that sum against the undertaking (a request within 1.1 to 1.5 plain builds).
- **`topo::copy_out::CopyOutError` already has words, an ending and a classification**, through the piece sort unit's `MassPropsError::BaseUncopied`. Each arm is rendered in `MassPropsError`'s rendering, read per case by `validate::classify_mass_props`, and reaches point containment as `PointInSolidError::BaseUncopied`, or as `PendingFace` / `CorruptFace` where the copy stopped on a face pending its surface or a row with no carrier (`CopyOutError::stopped_on`). The copy is of the whole body, so a dual refuses a solid for such a face of any solid of its body, where `f64`'s walk refuses only for a face of the selection (`work/dualfinish/a-duals-point-containment-refuses-a-solid-for-a-face-of-another-solid-of-its-body.md`). `CopyOutError` itself still has no `Display`. The switch decides what a finish says when its copy refuses, and should start from those words.
- **A copy's spline payload sharing is per call.** Two bodies that share one payload hold two after each is copied out. `chart_region::declared_chart` compares payload addresses across two bodies, which is harmless while only a finish reads a copy. A door that relates two copies has to copy them in one call, or compare payloads by content.
- **How to compare a copy.** Certificate-kind fields compare against the plain body's own copy (`topo::copy_out` module doc).

**From the bare-fields unit (PR 9108), for the switch's review.** A
dual's edge door (`topo::policy_lane::minting_attach` /
`minting_reattach`) runs `EdgeCurve::mint` alone, checks 1 and 2. The
base's door also runs checks 3 to 6 (`run_checks`). DL3 puts that
refusal at the node's finish, which is this unit's copy-out. The review
also tries to falsify that a document whose base refuses an edge at
checks 3 to 6 refuses at the dual's finish, at `Dual64` and at an
`Interval` base. The row that waits on it is
`a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`.

## 2026-12-13: the piece sort's copy per role read (from `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel`)

A dual reads a role its rays leave undecided at its base (`AtRestPolicy::roles_at_base`). Each such read copies the whole body out, re-certifying every edge and chart row of it, for one shell's sign, and nothing memoises the copy across one Boolean's selections. Measured by that unit's reviewer (best of 5, opt-0):

- `far brick ∪ needle` builds in 17–18 ms, against 11.4 ms with no copy. That is 6 copy-outs per Boolean, 5 of them of the same 6-face operand.
- With a 9-brick far body: 302 ms against 263 ms.

The switch removes it: one copy per finish, read by the base's own passes. No memo was built in that unit.

## Closed (2026-12-19): the switch (PR 9610)

No body at a dual is finished. `AtRestPolicy for Dual`'s finished and
leaf types are `topo::OverBase`: the base scalar's finished body or
leaf, with the dual body beside it. `finish`, `finish_assembled`,
`leaf` and `take` copy out (`topo::copy_out`) and run the base's own; at
an `Interval` base the copy is the base's leaf and its taker finishes.
The census, the flush, the records and the move are the base's; the
session box a placement or a graft asks is asked of the base, by type
(`FinishedBody::asked_at` and `placed_image`, no default; the pub door
`session_box_at` bounded on a scalar with no tangent; the edge door's
box read on the value). A refused copy reads as the base validator's
finding for the record it stopped on, one of the findings the base's
gate names of that defect (`CopyOutError::finding`). `Replay` is a box
scalar's leaf only.

- The split rim and the inside-out brick refuse at `Dual64` and
  `Dual<Interval>` as at their base, finding for finding. The edge door
  refuses a brick built at z = 1e30 at every scalar, so the far brick
  is reached by a move, which refuses as the base's move does (`topo`
  `over_base::rows`). A body past the box with its edges inside (a cone
  cap's apex) reaches the base gate's box check at a dual's finish
  (`over_base_delta_rows`).
- An edge the base's door refuses at checks 3 to 6 refuses at the dual's
  finish; `a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six`
  closed with it, and the riding move row too.
- Node for node, over the corpus and four refusing documents, a dual
  build bound to no record stands where its plain build stands, its
  refusals compared whole (`editor-core`
  `a_dual_builds_gate_refuses_where_its_record_does`); the finish gate's
  checks are held at `topo` on raw bodies, one row per check a mutant
  of the dual finish skips.
- Finishes: a dual build runs every finish its plain build runs, at an
  `f64` and an `Interval` base, but for two pinned exceptions, filed:
  `a-duals-gather-derives-the-verdicts-its-finished-arrivals-hold` and
  `a-dual-build-of-a-traced-profile-runs-a-whole-nominal-build-inside-itself`.
- Not done here, filed:
  `a-duals-role-read-copies-its-operand-out-though-the-operands-finish-holds-the-base`
  (the piece sort's copy per read) and
  `a-finished-body-hands-its-dual-body-to-every-reader-through-deref`.
- Cost at one slot, over the corpus: the ratio of totals read 1.17 to
  1.26 plain builds over boxes and loads (per document 0.79 to 1.83);
  the tour's stack-ups are not measured
  (`the-tours-stackup-cost-at-the-switch-is-not-measured`). The request
  unit (`a-sensitivity-request-is-one-gated-build-and-the-record-goes`)
  is next.
