# Design fork: a rest's head that stops short beside a thin sliver of the other face

- Protocol: `docs/DESIGN-FORK-PROTOCOL.md` at 9269d104dfe.
- Statement of the problem: `briefs/design-rest-head-sliver.md` at 95020933c9b on `embed/w3-briefs`. All designers get the same statement.
- Draws at 2026-12-20T16:40Z, from /dev/urandom:
  - arm byte 224 → **two designers** (224 ≥ 86);
  - label byte 97 → odd, so **Fable 5.2 = A**, Opus 5.5 = B.
- Ruling that it is weighed by designers: the row (`work/embed/a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim.md`, `design: true`) left open whether the reach is a new means or a fork; unsure, so treated as a fork. Whether it goes to Ev follows from the reports.
- Dispatched concurrently, 2026-12-20:
  - A (Fable 5.2, configured `fable`): `session_018u3gVK7pTkTqQQzw2jeohm`, 16:40:49Z;
  - B (Opus 5.5, configured `opus`): `session_018u3gVHTjDwBebXEaRiAfLS`, 16:40:52Z.

## First reports (rule 4), as delivered

- **B**, 16:46Z (`B-report-1.md`):
  - recommends one region reading over a connected patch of the carrier given by a cover (a capsule: a segment plus a reach; the ball is its zero-length case), so a piece's foot set is decided `Inside` by its real clearance from the trim, not by a ball half its length; the head's arm becomes "foot set Inside + height within the level", for every edge kind with a closed-form foot; the axis-box plane-cell arm goes; a head stopped by its budget refuses as a budget stop, never `InBand`/`Sliver`;
  - argument: the head asks a chart-oriented box (larger than the feet segment, and dependent on the chart's axes) and the ball's reach scales with the piece's length, so cost is O(1/angle); a capsule makes it O(log);
  - confidence `likely`;
  - rejected the framing in part (the diagnosis stops one level short: the head asks a question it does not need);
  - changes no ratified decision (cites `[one-way.readings]`; the README module-map row re-worded with the code);
  - asks for probes: the Slivers' heads' `Within.stop` and carrier kind under the trial wiring; the taper with P's chart turned 45°.
- **A**, 17:14Z (`A-report-1.md`):
  - recommends one reading at every dimension of the other face's closure: a piece is within the level where its distance to a carrier (the surface, a boundary edge's curve, a vertex) is within the level and its feet on that carrier are decided on the entity (an edge's span; the face's trim, decided by the piece's own distance to each stop exceeding its height plus the stop's error, one foot placed); the station and plane-cell arms go; the "set against a face's region" argument lives in `cell_region`; and a head stopped on its budget refuses as a budget, never `Sliver`;
  - argument: `piece_within`'s arms are instances of one reading complete only at dimension 0; the taper lacks dimension 2, and (measured) the EMBEDCORNER junction's `InBand` rests lack dimension 1 with a curved side: their feet lie on a boundary edge, read against a Cylinder and a Plane, tangential leave d = s²/2r;
  - confidence `likely` (the refusal fix `sure`);
  - rejected the framing in part (the brief's "beside a plane face's trim" is wrong in detail for EMBEDCORNER, measured on `B ∖ A`: 8 of 60 rests);
  - changes no ratified decision (provenance traced: PR 8452); says not a fork for Ev; flags that the sibling trim-floor row's Outside half and this Inside half should be one placement of a piece's feet with three outcomes, a re-wording to put to Ev with the sibling's PR;
  - off the question: `RestLine` should carry each head's stop.
- First reports compared: both keep the two levels and the head's place, both change the head's arm to decide a piece's feet against the trim by its real clearance (no chart box, no ball) inside `cell_region`, both type a budget-stopped head's refusal as a budget, both change no ratified text and reject the corner sector, the cell-region box-by-corners alone, a bigger budget and moving the head. They differ in reach: A adds the boundary-edge reading for curved pieces (dimension 1), which its probe shows the EMBEDCORNER rests need; B's capsule decides feet inside the face, which A's junction feet (on the boundary) are not. One round to reconcile.
- Round 1 dispatched 17:17Z: each shown the other's first report (`briefs/design-rest-head-sliver-round1-to-{A,B}.md` @ 739513cca9d), asked on reach (dimension 1) and on the inside test's spelling (capsule vs piece-to-stop distance), and whether it is Ev's.
- **B round 1**, 17:16Z (`B-report-r1.md`): moved to A on reach (A's probe: B's final state did not decide the junction, whose feet lie on a boundary edge) and on the inside test's spelling (the piece's distance to a stop less its height; the capsule withdrawn). Final state = A's: strata (surface, boundary edge, vertex), `cell_region` owns the argument with two set kinds, budget refusal typed, `Split::Rest`/`RestLine` carry the stop. Not Ev's for the head; the sibling trim floor should be the same placement with three outcomes, and its Outside half (where the least is attained, within the carrier's reach) may be Ev's, with the sibling's PR. Build order: refusal fix, then strata 1 and 2, then the sibling on the same placement. Agrees to raise the trim-error row from P3.
- **A round 1**, 17:16Z (`A-report-r1.md`): holds on reach (B's earlier state did not decide the junction; dimension-1 reading kept, in B's pointwise form). Moved to B's capsule as the default cover (A's own height-fattened cover is looser: floor √(e²+h²) − h ≈ e²/2h, needing e > √3 bands against 1 beside band-error stops), keeping the fattened piece as one arm of the cover where no chord-deviation bound exists. Not Ev's; the sibling is the same placement (Inside / Outside / Undecided), its `[topology.tiers]` re-wording landing with the sibling's PR. **The two crossed on the spelling** (B moved to A's fattened cover, A to B's capsule); reach is agreed. Round 2.
- **B round 2**, 17:17Z (`B-report-r2.md`): accepts A's round-1 final state, back to the capsule as default cover (a case: feet 1–1.8 bands from a band-error stop decide under the capsule only; its own fewer-floors argument was a cost, withdrawn); one wording change: the convexity arms are subsumed (a means inside the stratum arm), not kept. Sibling's Outside half: leans to marking the sibling's PR `[ev]` on the one sentence's re-wording; not blocking.
