## For Ev

**Recommendation (likely).** The two designers now agree on the whole final state. One decision is left for you, and it is a yes or no on that state, not a split between us: **an approximating surface stops holding its certificate, and nothing stores it.**

**Terms.** *Approximating surface* (`Surface::Approx`): a description of a surface with no exact spline form (an offset of a spline), a spline fitted to it, and the parameter window. *Its certificate*: the bound on the distance between the fit and the description. *Witness*: a fact a geometry type holds about its own numbers (unit length, a rotation, a positive size). *Projection*: a dual number to its value part, the base point of the tangent bundle; the identity at a scalar with no tangent. *Inclusion*: stored `f64` geometry read at `Interval`. *Finish*: the one gate that derives a body's verdict.

### The agreed final state

- **Two operations move things between scalars, one door each, the map fixed by the door's type and never passed in.**
  - The projection `T → T::Value`. Every stored record derives it. `value_view()` is the projection lent where it is the identity; a body's copy-out is the projection of the whole body, then the base scalar's finish.
  - The inclusion into `Interval`, on geometry only (carriers, surfaces, chart images, nets, frames, sizes), with a sealed list of targets.
- **No certificate crosses a scalar, and no geometry type holds one.** A stored record has no inclusion.
- **`Surface` is geometry in every variant.** An approximating surface is its description, fit and window. The bound between them is what the finish derives for each such face, as it does today.
- **There is no door that embeds `f64` geometry into a dual.**
- The closure-taking `map_scalar` doors go. What production hands them that is not a crossing (a signed-zero fold, a lower end, a midpoint) gets its own name.
- Carrying an edge's or a row's certificate under an isometry at one scalar is a different operation and is untouched.

### The decision: the offset certificate is stored nowhere

I recommended the body's surface slot last round. I now agree with the other designer that it should be stored nowhere (likely). What moved me is three readings of PR 8523's head:

- **The finish never reads the stored copy** (sure). `topo::validate`'s check says so in its own words: "the two-limb certificate is recomputed from the stored description and fit on EVERY call, and the stored certificate is not read."
- **Your text already says so** (sure). DESIGN `[surfaces]`: "a certificate bounding the distance, re-derived per face and never trusted from storage."
- **Nobody relies on "approximating implies certified" from a bare surface** (likely). This was the one reading that could have changed my answer. The description is read by two things only, both of them the re-deriving doors (`geom_brep::recertify_approx` and `OffsetFitLane`'s certify). Every other production site that meets an approximating surface reads the fit as the geometry it is, or declines the kind (`geom_brep::offset` refuses nesting, `topo::readback` has no canonical frame, `sweep::blend::reach` answers none). I read the match arms by search across about fifty files, not each function whole.

A slot would store a number that nothing reads, beside a sentence saying it is never trusted.

| | Stored nowhere (recommended) | On the body's surface slot |
|---|---|---|
| A face moved by an isometry | the geometry moves; nothing else. The next finish that validates the face derives the bound on the moved fit, which it does today whatever is stored | the slot's copy is carried too, and is still not read |
| Can the move now refuse where a carry could not | no change from today: the finish already re-derives, so a fit certified within rounding of ε can already read past it after a move | same |
| Copy-out's finish at the base | the surface crosses as itself; the base's finish derives the bound once. The special arm that earns it during the copy goes | the copy earns it, then the finish derives it again |
| What it costs to be wrong | if a later finish wants to skip the per-face grid for an unchanged face, the slot is added then; nothing is lost meanwhile | an unread field kept in step by hand through every move and copy |

**Ratified text that changes** (yours to approve):
- OFFSET-DESIGN O2 (`crates/geom-brep/README.md`): "`ApproxSurface::certify(spec, certifier)` is the sole door and its fields are private, so an uncertified approximating surface is unrepresentable." This goes. What protects a body is the finish's re-derivation (O5), which already runs.
- DESIGN `[surfaces]`: "a fitted NURBS carrying the intensional description of what it approximates plus a certificate bounding the distance, re-derived per face and never trusted from storage" becomes: carrying the description; the bound is derived per face by the finish.
- The validity row of DESIGN's canonical-places table names only "an edge's or pcurve row's certificate" as carried; it does not change.

**If you say no**, the alternative is the certificate kept on the surface but empty at a dual. Its cost is permanent: a surface read at `Interval` then cannot be a `Surface<Interval>` for that one variant, so every lane that reads surfaces takes a second type.

### The three smaller points, now agreed (none is yours)

- **No embedding of `f64` geometry into a dual.** I withdraw the pair I admitted. My sentence for it rested on import, and I had not read the sites: import's two embeds run at the concrete `Interval` (`step-import`'s `trim_cover` and `piece_box`), which the inclusion covers. The two generic ones, a skin's path and `RigidMotion::squared_as_stated`, are each marked in the code as owed to `f64-data-left-lifted…`. DL5.2 decides it: data "the model determines, built whole at `f64`" is one the code "builds … at `T`", and a constant "enters through the door that shows why it is one". Under the agreed state a skin's path is built at `T` from the document's values, and import writes one inclusion call at `Interval`.
- **The storing door's proof types** (`Proposal`, `Held`, `Along`, `Bisected`, `Advance`) are a door's working state, not stored records. But the projection has a sentence for them (a dual's proof on its value channel is the base's, bit for bit), and five hand-written field-by-field views are what the derive exists to replace. So they derive the projection and the hand-written views go. I agree with the other designer.
- **The other certificate-kind fields, at a dual:**
  - a chart row's `certificate`: typed like the edge's, so empty at a dual by type;
  - a row's `support` (the carrier, surface and band its checks read): part of what the certificate is about, so it goes inside the same type and is empty at a dual;
  - an edge's `locus`: the same; today it is `None` at a dual only by how the dual's constructor is written;
  - an edge's `turn`: stays. It is a selection (how the edge's interval sits against one period), which a dual takes on its value alone (DL5.3). The base decides it again at its own mint. Only its name, `CertifiedTurn`, misleads.

## For the orchestrator

**Your reading of where we stand:** right on all four. On 4 the two reports were already saying the same thing in different amounts; the list above is the full answer.

**Agreed or not, per point.** 1: agreed, stored nowhere. 2: agreed, no door. 3: agreed, they derive the projection. 4: agreed, as listed. No split is left; Ev's one decision is the ratified-text change.

**Checked against the tree at `4cc574df47` this round.**
- `topo::validate`: the O5 arm calls `lane.recertify(approx, tol)` on every approximating face, and answers `ApproxLaneUnsupported` where the scalar has no lane. Quoted comment is the code's.
- `.description()` on an approximating surface in production: `geom-brep/src/offset_fit.rs` (`recertify_approx`, `recertify_approx_at`) and `offset_fit_lane.rs` (two sites). Nothing else.
- `step-import`: `piece_box` takes `&Curve3<Interval>`; `trim_cover` returns `Cover<Interval>`. `sweep::skin` `minted` and `rigid_motion::squared_as_stated` carry the `owed(f64-data-left-lifted…)` comment.
- `RowSupport { carrier, surface, band, fitted, recorded }`, private to `pcurve_cache`.
- DESIGN `[surfaces]`, O2 and DL5.2 are quoted from the files.

**Not checked.**
- Whether a finish skips the O5 re-derivation for a face it finds unchanged in a finished operand. The comment says every call; I did not trace the callers of the check. If some path does skip it, that path trusts nothing stored either, so the recommendation stands, but the "no change from today" cell for a moved face should then read "derived at the next finish that validates it".
- The match arms on `Surface::Approx` were read as search hits (about fifty files), not function by function.
- On 3: `Proposal`, `Along`, `Advance` and `Bisected` are `pub` structs in a `pub mod` on `storing-door`, and the review pinned that the view does not compile from outside the crate. A derived impl of a public trait is public. I did not find why the pin wanted it private; if there is a reason, the types keep a crate-private projection and the derive is used under a crate-private trait or not at all. Worth asking the storing-door reviewer before the views are deleted.
- How an approximating surface comes to exist at a scalar other than `f64`, and whether any dual body holds one.

**My earlier sentences, corrected.** "Import embeds a file's carriers into a generic scalar" (round 2) is false: both sites are at `Interval`. "On the body's surface slot" (rounds 1 and 2) is withdrawn for "stored nowhere".

**Follows from the agreed state, to file or fold in.**
- `OffsetCertificate::rounds`, `carrying_rounds`, `map_approx`'s constant-closure certify, `SurfaceImage`, `ApproxSurface::map_scalar` and `copy_out`'s `approx_earned` arm all go.
- Whether `OffsetCertificate` survives as the certify door's returned finding (for a refusal's payload and for tests) is an implementation choice, not a design one.
- A door that mints an approximating face (`topo::replace_face`) still has to run the fit to tolerance to build it; it just returns geometry.
- One row for the three fields that become empty at a dual by type (row certificate with its support, edge locus), with the other designer's count over the dual corpus as its measurement.

**Waits on a build?** No.
