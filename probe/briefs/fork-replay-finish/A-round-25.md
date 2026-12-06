## For Ev

**The state gains one sentence, and I think it is yours to see.** Terms: a *plain build* is an ordinary evaluation with no derivatives; a number's *base* is its value without derivatives; a *finding* is a check that can refuse.
- A plain build makes most of its findings when a body is finished. One kind it makes mid-build, at the step: when a search proposes a number (where a curve meets a surface), the step checks that the number really lies where the search proved the answer is.
- Today a derivative-carrying build skips that check and relies on the separate plain build having made it. The state removes the separate build, so the check would be made nowhere.
- The fix is the same move the state already makes at each finish: the step runs the plain check on its base values, inside the same build, and then attaches the derivatives to the checked number. Nothing carrying a derivative is ever checked.
- **Yes or no:** the base values of a derivative-carrying build are checked by the plain checks wherever a plain build checks them, at a step as well as at a finish. (Your earlier yes covered finishes; this extends it to steps.)

## For the orchestrator

**The DL5.2 correction: accepted.** Read geom-core README, "A proposal (DL5.2) has no derivative the model determines". My clause was wrong.

**Door-time findings, traced.** Looked: `geom-brep/src/curve_face/store.rs` (module doc and `impl StoresCrossing for Dual<B>`); `topo/src/props.rs` (the `Dual` policy's lanes, `attach_edge`); `topo/src/pcurves/tier3.rs` (`RowAtRest`); the `AtRestPolicy` trait doc ("its tier-3 battery re-derives surface certificates (`OffsetFitLane::recertify`)…"); a grep of every design page for "base build". Each finding falls in one of four classes:
1. **Repeated by the base finish, so covered by the copy-out:**
   - the edge certificate at attach (`certifying_attach` at `f64`; check 2 re-certifies through `reattach_edge`);
   - fitted pcurve rows (check 8 certifies each stored row through `RowAtRest`);
   - the offset fit's surface certificate (the tier-3 battery's `recertify`);
   - the census, which is the `⊔` gate, `finish_assembled`, so the base's own `finish_assembled` runs on the copy.
2. **Refused at a dual today, and still refused** (a refusal, not a hole):
   - the shell (`ShellDoor` has no values at a dual);
   - the offset fit itself (`OffsetFitLane`);
   - the section and SSI marches (`section_lane`, `ssi_lane`);
   - a measure's quadrature (`QuadLane`);
   - a spline face's stored crossing (`StoreRefusal::NotBuilt`, store.rs).
3. **Made nowhere under the state as written:** the admission of a stored crossing parameter, `decide_admit` (bounded `Certifies`, `geom-core/src/solved.rs`).
   - `f64` runs it at the door. Its claim, that the number lies in the enclosure of the root its search proved, is not repeated at rest: check 3 re-derives the vertex's residual, not that enclosure.
   - The dual's `store` (store.rs) runs no check ("the base build made that finding"). With no base build, the claim is made nowhere, so "Not a weakening" is false as the text stands.
4. **Not a finding but a statement, which is available:** the reach. The dual's `store` hands on `found.along()`, the searched door's own statement (`Bounded::Lifted`). The search runs in this build on the value channel, so a dual door reads its reach from its own search, with no base build. The README's "the base build's reach" names the wrong source today.

**The state, completed.** A finding a base-scalar build makes at a door and not at its finish is made at that door, by the base scalar's door run on the dual's value view. The dual side then lifts the admitted value with its tangent, as `store` already lifts the candidate.
- This is the finish's copy-out at a door's grain, and nothing more.
- It crosses DL5.3's "on the dual's value as well as its tangent" exactly as the finish's copy-out already does. Gating the copied-out base *is* certifying a dual's values. So DL5.3's first bullet has to say this for both: hence the For Ev question.
- Admitted solves in the corpus: 0 (probe, bound report), so there is no figure for this check's cost.

**Exact words.**
- **geom-core README, DL5.2** (lines 218–220): "…and runs no check, since the base build made the finding (DL5.3). A dual reaches that side, never the admit door" → "…after the admit door has run at the base scalar on its value, so the finding is the base scalar's, made in the same build (DL5.3). A dual's value reaches the admit door; its tangent never does".
- **geom-core README, DL5.3, first bullet**: "It is closed to a dual by type, on its interior as well as at its doors, and on the dual's value as well as its tangent:" → "It is closed to a dual's numbers by type, on its interior as well as at its doors: what it reads of a dual is the base values, copied out at a finish or viewed at a door, and it runs at the base scalar;". The bullet's tail is already amended in the merged text.
- **geom-brep README** (line 1362): "a dual the meetings its base build finds" → "a dual the meetings its value finds". True by `impl Decide for Dual` (`dual.rs`, `sign_within` delegates to `self.value`).
- **geom-brep README** (line 1395): "at a dual the base build's reach is stated beside the lifted value" → "at a dual the searched door's reach, read on the value, is stated beside the lifted value". True of `Bounded::Lifted(found.along())` (store.rs).
- **DL3, after the certificate sentence:**
  > A finding a base-scalar build makes at a door and not at its finish (a proposed number's admission) is made at that door by the base scalar's door run on the dual's value, and the dual side lifts what it admits.
- **DL3's foreclosed list:** add "a door-time finding left to a build that does not exist".
- **DESIGN `[topology.tiers]`:** unchanged.
- **ERROR-DESIGN open questions:** "**Vector-forward duals / reverse mode** — pure performance; revisit when the Band 4 corpus prices n-pass sensitivity runs." → "**Reverse mode** — pure performance; revisit if a request's parameter count outgrows the compiled slot counts. Vector-forward duals are adopted (DUAL-DESIGN DL3)."

**Built state, not today's tree:**
- the dual `store` calling its base scalar's `store` on the value view, which needs `B: StoresCrossing` with `decide_admit` reachable at `B`;
- DL5.3's reworded bullet.

**Not traced:** whether any other door outside `curve_face` runs a `Certifies`-bounded check at `f64` that the dual skips without a typed refusal. I found none by grepping design pages for "base build" and `geom-core/src/solved.rs` callers for `decide_admit`. A grep over `Certifies` bounds in doors would settle it; the unit should run it before landing.
