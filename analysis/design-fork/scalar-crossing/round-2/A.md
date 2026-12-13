## For Ev

**Recommendation (likely).** Both designers now agree on most of the final state. One narrow split is left for you (decision 2 below).

**Decision 1: where an approximating surface's certificate lives. Recommendation: not inside `Surface` (likely).**
- An approximating surface (`Surface::Approx`) is a fitted NURBS that stands in for what it approximates, such as an offset. It is geometry: its description, its fit and its window.
- The bound on the fit's distance from the description is a fact about a face of a body, so it belongs to the body's record of that face, not to the surface.
- This is how an edge already works: the edge's certificate sits on the edge record (`EdgeCurve`), never on its curve (`Curve3`).
- Consequences:
  - Moving `Surface` to another scalar is total and crosses it as itself.
  - The special image type `SurfaceImage` and the carrying `ApproxSurface::map_scalar` go.
  - No crossing can carry a certificate, because no geometry type holds one.
- This changes the representation that OFFSET-DESIGN O2 ratified ("a fitted NURBS carrying the intensional description … plus a certificate"), so it is your call.

**Decision 2: one door or two for moving geometry between scalars. Recommendation: two doors over one shared walk (likely; the other designer leans one door).**

Terms:
- *π, the projection to the value channel*: a dual number to its value part, its base point in the tangent bundle.
- *ι, the inclusion into `Interval`*: an `f64` as a point enclosure, or an `Interval` re-read as its certified bracket.
- *The walk*: the derived code that applies a map to every number in a record. It is written once in both states.

The two states:
- **Two doors (lean).**
  - π is admitted by every stored record and by a proof made on the value channel.
  - ι is admitted by geometry only.
  - Each door's bound states which records have a meaning at it.
- **One door.**
  - One trait over a closed list of sealed maps.
  - A record that has a meaning at only some maps leaves the trait and gets its own view.

The test case is the storing door's proof types (`Proposal`, `Held`, `Along`, `Bisected`, `Advance`). A dual's proof, read on its value channel, *is* the base's proof bit for bit, so π has a sentence for it. An `f64` proof read at `Interval` claims nothing at the enclosure's meaning, so ι has none.
- Under two doors, they implement π and not ι, and the bespoke dual-to-base view goes.
- Under one door they cannot join the trait. They keep the private view the storing-door review gave them, which is a second door spelled by hand. That is why I lean two.
- If wrong: two doors costs one more name. One door costs a hand-kept list of records that opt out, plus their private views.

**What both designers agree on.**
- No certificate crosses a scalar.
- `EdgeCurve::carried` and the isometry moves are same-scalar carries, not crossings.
- The `map_scalar` doors that take a closure (`UnitVec3`, `RigidMotion`, `Frame`, the NURBS nets, `ApproxSurface`, the profile steps) go.
- The maps production hands them that are not crossings get their own names: the signed-zero fold, `x.lo()`, `point(x).unwrap_or(NAN)`.
- The value view and the inherent enum doors are one function today.

**What a move to another scalar promises, per pair of scalars.**
- **π, from a dual to its base:**
  - numbers: the base's, bit for bit, by DL1;
  - witnesses (unit length, orthonormal frame, positive size): kept, apart from the filed `Dual<Interval>` frame-squaring defect;
  - value-channel proofs: kept;
  - certificates: none (below).
- **ι, from `f64` (or an `Interval`) to `Interval`:**
  - numbers: as point enclosures;
  - frames: re-enclosed as the enclosure of their polar factor;
  - proofs and certificates: never kept.
- **A constant embedding into a dual or a `Sym`** (`Embed` at a generic `T`): no door.
  - The other report admits it ("constant, zero tangent").
  - I do not. DL5.2 makes a constant enter through a door that shows why it is constant.
  - `work/scalar/f64-data-left-lifted…` already lists `Embed` as owed.
  - The production users (`rigid_motion::squared_as_stated`, `sweep::skin`'s path) are that row's debts, not sentences.

**A correction to my first report (sure).** I wrote that "an edge's and a row's certificates are `T::Carries`, so a dual holds none by type". That is true of the edge and false of the row:
- `EdgeCurve::certificate` is `T::Carries<Certificate<T>>`, which is `Uncertified` at a dual.
- `PcurveCache::certificate` is a bare `PcurveCertificate<T>`.
  - `PcurveCache::certify` and `certify_stated_image` are bounded `T: Decide`, and `Dual<T>` implements `Decide`.
  - So a row certificate can be minted at a dual, which DL3 forecloses in text ("a certificate made at a dual").
  - Whether any dual body holds one is unmeasured.
- The fix is the edge's: the row's certificate becomes `T::Carries<…>`. That makes "no certificate at a dual" true by type, and makes copy-out's drop forced rather than chosen.

## For the orchestrator

**What moved me, and what did not.**
- **Moved on 2.** The other report's "geometry holds witnesses, a record holds certificates" answers my own first argument better than my answer did.
  - My `T::Carries` on `ApproxSurface` still needed `SurfaceImage`: a crossing of a `Surface` returning a different type for one variant, and lanes reading that spec type.
  - Theirs removes the special case.
  - I also now think the slot may hold nothing (next point).
- **Not moved on 1.** The other report's own table has rows that the proof types cannot join, and its own orchestrator notes record that "no map on a proposal" was the storing-door fix. One trait plus opt-outs plus private views is two doors with one undeclared.
- **Not moved on the constant embedding** (above).

**On 2, read from the tree at PR 8523's head (`4cc574df47`).** These are the production readers of an `OffsetCertificate` reached through a `Surface` or `ApproxSurface`:
- `topo::transform::map_approx`: copies the whole record onto the moved surface through `ApproxSurface::certify(spec, |_,_,_| Ok(certificate))`. This is a same-scalar isometry carry.
- `topo::copy_out` (around line 153): reads `source.certificate().rounds` from the *dual* source and stamps it on the base's earned certificate through `carrying_rounds`. This is a field read off a dual's surface record.
- Nothing else in production. Every other `.certificate()` near approx/offset is a test, `assert_certificates_agree`, or `copy_out`'s comparison helper. The fields `hull_sup`, `on_locus_max`, `normal_floor`, `curvature_reach` and `rounds` are written by `offset_fit` and read only by its own refusals before minting. `pair_section`'s `certificate.hull_sup` is an `SsiCertificate`. `certify.rs`'s `limbs.hull_sup` is the NURBS lane's.
- The validator re-derives (DESIGN `[surfaces]`: "re-derived per face and never trusted from storage").

Under each final state:

| | Who holds the certificate | Who reads it | A face moved by an isometry | A surface with no body (a carrier handed to a lane, a fixture) |
|---|---|---|---|---|
| **My first (on the surface, `T::Carries`)** | `ApproxSurface` (`Uncertified` at a dual) | `map_approx`. `copy_out`'s `rounds` cannot compile at a dual | `map_approx` carries it | carries it; lanes get `SurfaceImage` |
| **The other's (on the slot)** | the body's surface slot | `map_approx`'s successor on the slot. `rounds` goes | the slot is carried by the move, as an edge's record is | pure geometry, crosses as itself |
| **Minimal (lean)** | nothing stored. The certify door returns the certificate as its finding; the face's finish derives it | no one, as today | geometry moves. The finish derives again, as O2 says | pure geometry |

Between the slot and nothing: `[one-way.places]` (a certificate is read wherever its support is bit-identical) would justify storing it on the slot. O2 and `[surfaces]` say it is never trusted from storage. Those two ratified texts conflict in spirit for this one certificate. Today nothing reads the stored copy, so the minimal state is the one with no unread data, and the slot is where it goes the day a finish reads it. `OffsetCertificate::rounds` and `carrying_rounds` go in both. I would put both to Ev as one choice: off `Surface` (sure); slot or nothing (unsure, minor).

**On 3, field by field** (read, not run):
- `EdgeCurve::certificate`: `T::Carries<Certificate<T>>` (`certify.rs` struct; `dual.rs`: `Carries = Uncertified`). `EdgeCurve::uncertified` sets `T::uncertified()`. Mine was right here; the other's "has the field at every `T`" is true of the field and not of a record in it.
- `EdgeCurve::turn`: `Option<CertifiedTurn<T>>`, not `Carries`. At a dual, `uncertified(minted)` keeps `minted.turn`, "the turn check 2 decided" at the mint. So a dual edge holds a turn decided on its value channel. It is a decision rather than a bound; `restated_spec` drops it and the base derives it.
- `EdgeCurve::locus`: `Option<LocusCertificate<T>>`, not `Carries`. It is `None` at a dual's mint: `attach_edge` for `Dual` ignores `_locus` and calls `policy_lane::minting_attach`, and `uncertified` writes `None`. That is by construction, not by type. `try_with_remapped_surfaces` clones `self.locus`, which would carry one if it existed.
- `PcurveCache::certificate`: bare `PcurveCertificate<T>`, mintable at `T: Decide`, which a dual meets (correction above). `support: Option<Arc<RowSupport<T>>>` is the same.
- So both of us were partly wrong: the edge's certificate is typed, while the row's, the locus and the turn are not.

**Does my recommendation wait on a build?**
- The other designer's M2 (seal the three closure doors and compile) sizes the non-crossing doors but changes neither fork. It does not wait.
- My count of claims held at a dual over the dual corpus (rows with a certificate, edges with `Some(turn)`/`Some(locus)`, `Approx` faces) decides only whether the row's `T::Carries` fixes a live DL3 breach or closes a hole nobody walks through. Either way the type change stands. It does not wait. Please file "a row certificate is mintable at a dual (`PcurveCache::certify` bounded `Decide`)" under BOXFINISH with that count as its measurement.

**Checked against the tree:** every claim in this message except two:
- I could not check that no dual build holds an `Approx` face.
- The visibility the storing door's private view would keep under π (`pub(crate)` derive) is unchecked.
- The other report's "about sixty `Interval` read sites" was not re-counted.
