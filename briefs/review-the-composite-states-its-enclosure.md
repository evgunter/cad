# Review brief: the ring composite states a bracket that encloses its root (PR 9147)

- **PR** 9147, branch `scalar/the-composite-states-its-enclosure`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is `4c9c76dfddd8e5600e7020c5236ff764ce374d35`.
- **Row** `work/scalar/a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md`, whole, above all "The walk's bracket, measured" and the PR's dated re-measurement section.
- **Implementer brief** `briefs/the-composite-states-its-enclosure.md` on branch `scalar/briefs`.
- **Ratified text**
  - `crates/geom-core/README.md` DL5.2, as ruled on `[ev]` PR 8145 (2026-12-04): a searched crossing's check encloses the root; a value is proposed only where nothing else will do.
  - `docs/DESIGN.md` `[simple.conditioned]`: nothing charges, pads or estimates float rounding; a formula that loses digits is re-posed.
  - `crates/geom-brep/README.md`'s storing-door paragraph, which this PR re-words. Its before and after are quoted in the PR body.
- **Precedent** PR 8161: the conic's bisected root and the line × chart crossing are admitted only inside the bracket their search proved. This PR gives the ring composite the same shape.
- **Tier** DUAL, a concurrent pair (letter H). Read the whole unit.

## Known state of CI

- Hosted `gate ok` is red on the frozen head (run 49084852593) through the slow set alone, on `offer_rows::every_withdrawn_tolerance_stays_withdrawn`. The author says this is main's own red, GREEN's open row `work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`, and that the slow set ran it only because the PR edits `offer_rows.rs`. Confirm the printout is main's, or show that it is not.
- The demos `[render]` run is the orchestrator's to read. You do not need it.

## Claims to falsify

1. **The bracket encloses the model's root at an enclosure scalar.** At Interval, the stored `[lo, hi]` holds the exact root of the residual as `implicit_residual` writes it, on the model's own `f64` data.
   - Build an oracle of your own; do not reuse `enclosure_rows`' oracle. Run it on the PR's eleven fixtures and on cases the PR does not name:
     - a steep crossing;
     - a crossing at or within a band of a knot, where `speed_hi` is the larger of two pieces;
     - a crossing within the band of a span's near end, the `past_the_end` path;
     - a crossing the walk's halving cannot prove a side for, so that the ends move alone;
     - a carrier of degree higher than cubic, if the composite admits one.
   - Run the PR's two mutants, then try your own: drop one end's side proof, hull the ends instead of keeping them apart, take the smaller piece's `speed_hi` at a knot, or cut `BISECTIONS`. Report any mutant that stays green.
2. **At f64 the bracket misses the exact root by up to 0.057 band. Is that faithful to DL5.2 as ruled on 8145?**
   - The PR says the miss is f64 rounding, which `[simple.conditioned]` forbids charging, and that DL5.2's "proved enclosure" at f64 is the real-number reading's. It files this as a P3 wording row (`work/scalar/dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings.md`).
   - Read 8145's ruling and DL5.2's text, and say whether that reading is already what they say, or a change to a ratified decision that needs Ev before merge.
   - Then the practical half: find a fixture where the f64 answer (`In` / `OnEdge` / `OnVertex` / `Outside`) near a trim edge or vertex differs from what the exact root reads. If none can, say why.
3. **The storing door proves the bracket again, and only a bracket reaches it.**
   - The composite arm of `certify.rs` `admit_stored` runs `inside()`, then re-reads the sign change at the bracket's ends (`spline_composite_stored_root_bracket`, shared with the conic), then ON.
   - A span end's own bracket (`crosses: false`) skips the sign read. Is that sound? Can a proposal the walk did not mint reach the door: is `Bracket` sealed, and is `Bracket::stated` test-only in fact?
   - Are `Unbracketed` and `OutsideBracket` reachable only by a mis-built proposal?
4. **The walk's changes keep every crossing main found and add none that is not there.**
   - The changes: a fixed `BISECTIONS`; at Interval the ends move alone when a halving's side is unproved; at f64 a middle that rounds to an end keeps it.
   - The `past_the_end` rule is the PR's disclosed deviation: a near end whose residual reads the far side's sign within the band. Show whether it can drop a real crossing that sits within the band of that end, or report a crossing twice across a span boundary.
   - Compare the crossings found on main and at the head over the suites the PR moves.
5. **DL1 at a dual.** A dual's walk takes the plain run's branches, and `Proposal::on_value_channel` / `Bracket::on_value_channel` give the plain-T run's bracket bit for bit.
   - Test it at `Dual64` on the fixtures of claim 1. The SPLICE row `a_joined_ends_searched_root_reads_at_a_dual_as_its_base_build` is one such case.
   - Watch the "middle rounds to an end" test and the Interval-only side proofs: does the dual take the f64 branch?
6. **Every moved row now reads what the model's root does.** For each row the PR body lists as moved (geom-brep `rows`, `crossing_parameter_rows`, `store_rows`; topo `reach_rows`, `planar_lane_carrier_rows`, `face_reading_rows`, `offer_rows`' census; SPLICE's `end_rule_rows`), check the new answer against an independent oracle, not against the PR's prose.
   - Above all, the arc and the brick split together at (1.5, 0.556), and `a_spline_crossing_on_the_trim_reads_the_edge` reading `OnEdge`.
   - Measure whether any body of the python suite or the demos answers differently from main. The PR ran python on an earlier head (`e8365400a`) and did not compare against main.
7. **The readers' API is as the PR states, and its reach is an upper bound.** The PR states what a composite crossing hands its readers ("What a composite crossing hands its readers now"); the held row `a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone` will be specified on that text, so a wrong sentence there is a finding.
   - `speed_hi·(hi − lo)` bounds the carrier's length over `[lo, hi]`, including at a knot and at Interval.
   - `Place::decide_each` gives `Each::Every` with one or two scalars at f64, and up to four at Interval before `Each::Stretch`.
   - `Along::decide_every` (chord ± arc against the band) is sound.
   - `every_candidates` lost its joined-by-stretch arm and its `on` argument. Name what that arm decided that is now answered differently or refused.
8. **Gates, prose, cost.**
   - Each of these says what the code does, and no prose still names a removed item: the README re-wording, the module docs, `Each::Stretch` and `decide_each`, `StoreRefusal::said` for `Unbounded`, and `spline_face::settle`'s doc, which the PR left unchanged.
   - The removed items are `knot_crossing`, `bisect_row`, `side_at_half`, `reach`, `within_the_band`, `knot_reach`, `piece_divisor`, `Along`'s `lever` and `Held::Stretch`.
   - The sweep's pattern and blind spot are complete.
   - Cost: the fixed `BISECTIONS` and the per-end side proofs at Interval. Time a spline-heavy row on main and at the head.

## Context the PR does not carry

- BOXFINISH's open PRs 9104 (`boxfinish/two-doors`) and 9127 (`boxfinish/piece-sort`) touch the same ground:
  - `cross.rs`, including the value-channel maps of `Held::Stretch` and `Along`'s `lever`;
  - `store.rs` and `store_rows.rs`;
  - `composite/rows.rs`, plus `crossing_parameter_rows.rs` (9104);
  - `certify.rs` and topo's `reduce.rs` / `face_reading*.rs` / `reach_rows.rs` (9127).
- The textual conflict is not a finding. A place where this PR's types cannot carry what those PRs add is one.
- SCALAR's open PR 9145 (rows only, `line_patch.rs` ground) is coupled through `cross.rs`'s `Each::Stretch`. The PR body says `Each::Stretch` now means only a line cell the closing could not narrow, or an enclosure bracket whose ends stand apart.

## Your label and isolation

- Your prompt names your label (R1 or R2) and your rows branch, `scalar/review-composite-<label>`. Another reviewer reviews the same head under this same brief.
- Until your report is delivered:
  - do not fetch, check out or read any other `scalar/review-composite-*` branch;
  - do not read any PR comment on 9147 dated after 2026-12-13T09:21Z;
  - do not read `analysis/` branches.
- If you glimpse any of them by accident, say so in your report.
