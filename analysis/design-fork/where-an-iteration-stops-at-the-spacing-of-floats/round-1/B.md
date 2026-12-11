## For Ev

**Recommendation (likely).** An iteration that floats hold back should stop on what it can see of its own progress, not on a number for how large rounding is. Two separate changes follow from that, one for each site.

1. **The march: replace the fitted noise with a test the arithmetic decides.** Newton stops when it reaches its target (1% of ε, which is a share of the tolerance budget and has nothing to do with rounding), or when its fixed iteration cap runs out. If it stops at the cap short of the target, one `Interval` reading of the residual is taken over the *cell* of the state: the box between the floats adjacent to the state's coordinates, which is the finest place the state could be named.
   - **Zero inside that enclosure:** the state is settled as finely as floats can name it. It is kept with that enclosure as its residual, provided the enclosure lies within ε.
   - **Zero inside, but the enclosure reaches past ε:** the march refuses `SettlingUnresolvable`. The refusal carries the enclosure and the float spacing it was read over, so the story is something observed, not predicted.
   - **Zero outside:** there is no locus here. This is the geometric signal, and it stays clean.

   This deletes `SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`, `Readout`'s `noise`, `SSI_SETTLE_MAX` and the refusal at mint time. A carrier built from states that settled coarser, but still within ε, is judged by the certificate, which is the one gate.
   - **Re-pose the residual too.** Evaluate it about a local frame shifted to the operands. That is the general form of what `Readout::about_partner` and `carrier_net`'s `Frame` already do. The shift is exact wherever it matters: when an operand sits far from the origin compared with its size, its coordinates are within a factor of 2 of the shift, and subtracting two floats that close is exact (Sterbenz).
2. **The carrier net: keep the number, fix its name and its use.** `CarrierNet::rounding` is the width of an `Interval` enclosure. That is inside the principle ("evaluated at `Interval`, whose enclosure is the bound"), not a rounding value held at `f64`.
   - **Rename it to what it is**, "the width no halving removes". At a family scalar (a whole box of parameter values) it is the family's spread, not rounding at all.
   - **Stop through the existing stop rule.** Limb 2's rounds should stop through `crate::descent`, the crate's existing stop rule. It is "stop when refinement stops paying" from `[tolerance.measure]`, decided on whether a round paid, as the `props` lanes already do. The ε gate (`rounding ≥ 16ε`) and `ROUND_FLOOR_FACTOR` go.
   - **Take the kernel-limit story from why the rounds stopped** ("stalled at the carrier's own width" or "ran out of work"), not from `KERNEL_LIMIT_ROUNDING_FACTOR` and `KERNEL_LIMIT_EXTENT_FACTOR`.
3. **Leave `ssi/compensated.rs` alone.** It is an enclosure builder (error-free transformations with a rigorous bound, returning an `Interval`), and its internal error terms *are* the enclosure while it is being built. It is on the `Interval` side of the line, and its kind of site is already listed in the README.

**Premise check (sure on the first two points, likely on the third).**
- **They are two different things.**
  - The march's `noise` (a count of ulps times the float spacing) is an `f64` estimate of rounding. The principle forbids exactly that. Its own docs say it is "1.3 to 2 times the measured need, not a bound".
  - The net's `rounding` is part of an enclosure, which the principle allows. Its defect is the fitted factors it is compared with, and its name.
- **The spacing of floats, read as a fact about representation, is not a rounding bound.** "No cell can be cut finer than one gap" (`exhaust`'s `BelowResolution`) and "no state can be named finer than its cell" are facts. A *count* of gaps that a computation's error is supposed to span is an estimate. The design above keeps the facts and drops the counts.
- **The real flaw in the march is that "Newton did not reach its target" means two things.** It can mean "rounding stopped it" or "there is no locus here". Callers read failure as the second: the slab bisection takes a failed Newton as "outside", and a step "into nothing" ends or refuses the branch. A target below what floats can resolve therefore turns arithmetic into geometry, which is the "lost the branch" the fitted constants were added to hide. The cell test separates the two by construction.
- **Most of today's settling refusals are re-posing defects or past the box.**
  - Inside the box: a plane against a spline wall at 520 m with ε = 1e-12 is an admitted run (box 1e3 m, least ε ≈ 2e-13). It refuses today only because the residual is evaluated in world coordinates: 8 ulps of 520 m ≈ 0.91ε.
  - Past the box: the 2.2e6 m and 1e8 m test fixtures are outside the session box, where the box predicate's "past the box" is the right story, not the march's.

**Ratified text I would change (an `[ev]` decision).**
- **The README's "Float rounding" section** would gain one sentence: "An iteration whose progress floats end stops on what it observes of itself — its target met, or a reading at `Interval` over the cell its state can name, or the stop rule's stall — never on a count of ulps." Together with PR 8299's sentence, this says plainly that an enclosure's width and its parts are what the `Interval` side holds and reads.
- **The `crates/geom-brep/README.md` paragraph on limb 2** names `ROUND_FLOOR_FACTOR` and `KERNEL_LIMIT_ROUNDING_FACTOR`. It would be reworded to the stop rule and to stories taken from the stop reason.
- **Provenance:** this checkout's history is grafted, so `git log -S` finds no commit that wrote either text, and I found no wording of yours. Treat it as agent-written description of the code.

**The options as final states.**
- **A, recommended: stop on observed progress; decide at `Interval` over the state's cell; re-pose the residual.**
  - *What it makes true:* no fitted rounding constant anywhere in either iteration, and one story per refusal, read from an enclosure. A refusal for "can't settle" can no longer happen where the floats could in fact name the state.
  - *What changes:* which bodies certify. The 520 m wall should certify (likely, not run; at 500 m it certifies today with samples at 0.45ε). Cases out of the box refuse with the box story.
  - *Cost:* an `Interval` evaluation of the system, taken only when Newton stops short.
  - *Reversibility:* easy to reverse; it is local to `march.rs` and `projected.rs`.
- **B: measure the noise at `Interval` instead of fitting it.** At mint time, enclose the residual at the reach's far corner and use that width as `noise`. It keeps the early refusal and drops the ulp counts. But it is still a rounding bound held as an `f64` value at a site, against PR 8299's sentence. One sample point's width is not every state's, so "lost the branch" can still happen at states that differ from it. Not recommended.
- **C: exempt untrusted iterations' stops from the principle.** No code change, but it keeps constants that change which bodies settle ("lost at two ulps, found at four"). It also reads against "yes, I want to keep this principle". Not recommended.

**Worked example (the subtle case).** A wall at 520 m, ε = 1e-12.
- **Today:** noise = 8 × ulp(520) = 8 × 1.14e-13 = 9.1e-13, which is past 0.5ε, so the march refuses before it starts.
- **Under A:**
  - The residual is read about the wall's own box. The wall's coordinates there are about 1 m, so evaluation rounds at about 1e-16 and Newton reaches 0.01ε.
  - Placing each state back in world coordinates costs one rounding of at most ½ulp(520) ≈ 0.06ε. That is the coordinate floor the admission rule already covers.
  - If a wall 1 km across at the least admitted ε still stops short, the cell test says whether that is the arithmetic (refuse, with the enclosure) or the geometry (no locus).

**Confidence.**
- Recommendation A for the march: likely.
- The carrier net's number is an enclosure part, not an `f64` rounding bound: sure.
- The descent stall is enough for liveness near the band, where today's ε gate keeps rounds going while a bound is just above ε: unsure. It needs measuring, and if it is short, the fix is the round reporting the part of its bound a halving removes, as the `props` lanes do.
- The exact-shift claim: likely.
- Leaving `compensated.rs` alone: sure.

## For the orchestrator

- **Read-only throughout.** I ran nothing and made no worktree, so there is nothing to clean up. Everything was read from `origin/main`. Claims about which bodies certify under A are not measured.
- **Brief errors:**
  - The brief files the net's `rounding` as "an `f64` value that holds how large rounding is". It is part of an `Interval` enclosure's width, and at a family scalar it is the parameter spread (see the docs on `CarrierNet::rounding`). The track that removes rounding charges should class it as the `Interval` lane: out of scope, with a rename owed.
  - The brief does not say that the march's far-reach tests (2e6 m and 1e8 m) are outside `SESSION_BOX_EXTENT` = 1e3 m.
- **Assumption:** the system residuals can be evaluated at `Interval`, which I think holds because the surfaces are generic over `Real`. If `LocalSystem` is `f64`-only, A needs an `Interval` twin of the residual.
- **Defects found off the question** (file per the usual rules; `geom-brep` program):
  1. `march.rs`'s slab bisection treats any `newton_refine` failure as "outside" (`_ => hi = m`), so a stop caused by rounding moves a branch end inward. It is the same overloading as above and goes with A.
  2. `recourse::kernel_limit_end` takes `extent · 2⁻⁵²` as a stand-in for "this width is the edge's own rounding". The width actually scales with the controls' distance from the frame origin, and in an operand's chart frame that is not the edge's length. So "split the edge into shorter edges" may be the wrong lever (unsure; check where `framed_carrier_net`'s frame origin sits).
  3. Whether the raw public `ssi::*_ssi` doors ask the session-box predicate. If they do not, out-of-box operands reach the march at all, which is the only reason its far-reach refusal is exercised.
  4. `ssi/compensated.rs` is a second enclosure arithmetic (double-word, midpoint and radius) outside `geom-core`, next to `geom_core::exact`. It is sound, but arguably belongs in `geom-core` beside `Interval`. That is a placement question, not a design fork.
- **Who uses the target today:** `MarchTol::settling()` is read by `newton_refine`, the march's residual test (`reach = ε + settle`), `boundary.rs` (its root settle) and `pair.rs` (586, 615). Under A each takes the target plus the cell-test outcome. A state's own settled residual replaces the single `settle` value in the residual test.
- **For the fork:**
  - The README's "Float rounding" sentence and the `geom-brep` README's limb-2 paragraph are the ratified text concerned.
  - `[tolerance.measure]` ("until refinement stops paying (a floor no round removes)") is existing DESIGN text that A follows.
