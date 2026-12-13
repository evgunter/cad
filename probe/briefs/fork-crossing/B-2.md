## For Ev

**Recommendation (likely).** The two reports now agree on everything but one point, and I have moved to the other report on the first of the three.

**Agreed final state, in my words.**
- Moving geometry or a record between scalars is two operations, and each has one door whose map is fixed by its type, not passed as an argument.
  - **The projection** `T → T::Value` (a dual to its base; the identity at `f64`, `Interval`, the probe). Every stored record derives it (PR 8523's derive, with its lift argument removed). `value_view()` is this map lent where it is the identity; a body's copy-out is this map on the whole body, then the base's finish.
  - **The inclusion** of stored `f64` geometry into a lane scalar, sealed by a list of targets with one sentence each (the shape `UnitVec2::lifted` already has). It exists on geometry only: carriers, surfaces, chart images, nets, frames, sizes.
- No certificate crosses a scalar, by type. A stored record has no inclusion at all.
- The closure-taking `map_scalar` doors go. What production hands them that is not a crossing (a signed-zero fold in import, a lower end, a midpoint) gets its own name.
- Carrying a certificate under an isometry at one scalar is a different operation and is untouched.

**Still split: where an approximating surface's certificate lives.** One of two; I lean the second, weakly (unsure), and it is the only thing here that changes ratified text.

**Terms.** *Witness*: a fact a geometry type holds about its own numbers (unit length, a rotation, a positive size). *Certificate*: a bound a certifier earned about a record (an edge's residual, a fitted offset's distance from what it approximates). *Spec*: a record's statement without its certificates. *Approximating surface*: a description (an offset of a base surface), a spline fit of it, and a certificate bounding the distance between them. `T::Carries<C>`: an associated type that is `C` at a certifying scalar and an empty marker (`Uncertified`) at a dual.

### What moved me, and what did not

- **Moved, and my first argument is answered.** I proposed one walk taking any sealed lift, with "a pair of scalars with no sentence excluded by the bound". The trait's signature (`crossed_to(&dyn Lift<T, U>)`) cannot do that: a record implements it for every lift or for none. The storing door's proof types show it: they have a sentence under the projection and none under an inclusion, so they had to lose the trait entirely. Fixing the map per door is what makes my own sentence true. (sure)
- **Also moved:** a stored record included from `f64` into `Interval` (an edge as a spec of point enclosures) has no production caller, and `geom-core` DL5.2 says such data is built at the lane scalar, not lifted. My shape admitted that pair; it should not compile. (likely)
- **Not moved:** putting the offset certificate on the surface as `T::Carries`. It removes the certificate at a dual, but not at the inclusion: an approximating surface read at `Interval` still cannot be a `Surface<Interval>`, so the lanes get a second image type for that one variant. That is the special case I objected to, kept.

### Fact 3, settled against PR 8523's head (sure, read from the struct definitions)

| field | type | at a dual |
|---|---|---|
| edge `certificate` | `T::Carries<Certificate<T>>` | `Uncertified`: holds nothing, by type |
| edge `turn` | `Option<CertifiedTurn<T>>` | bare; the dual's mint passes its own decided turn through (`EdgeCurve::uncertified`) |
| edge `locus` | `Option<LocusCertificate<T>>` | bare; `None` from the dual's constructor |
| edge `reading` | `Option<Curve3<T>>` | a derived cache, kept |
| row `certificate` | `PcurveCertificate<T>` (two `T` numbers) | bare at every scalar |
| row `support` | `Option<Arc<RowSupport<T>>>` | bare |
| surface `certificate` | `OffsetCertificate` (all `f64`) | bare at every scalar |

So each report was half right. Mine was wrong that the edge's certificate is held at a dual. The other's is wrong that a row's certificate is `T::Carries`, and wrong that the offset certificate is "the one" typed differently: four other certificate-kind fields are bare too. "A dual holds no certificate by type" is true of one field of six today.

### Who reads a stored offset certificate (the measurement, by reading)

Production code that reaches an `OffsetCertificate` through a `Surface` or `ApproxSurface`:
- `topo::transform::map_approx`: copies it whole onto the moved surface (same scalar).
- `topo::copy_out::copied_out`: reads `rounds` only, to put on the certificate the base earns.
- `topo::copy_out`'s comparison and `topo::fixtures`: compare two for equality.

Nothing reads a bound from it (`hull_sup`, `normal_floor`, `curvature_reach`): no tier-3 check, no lane. (likely: a filtered search of non-test code, not a compile.) It is written by the fit and afterwards only copied and compared.

### The split, as two final states

| | **S1: on the surface, typed `T::Carries`** | **S2: beside the surface, on the body's surface slot** |
|---|---|---|
| Who holds it | `ApproxSurface<T>`, inside the `Surface` enum; empty at a dual | the slot, as `EdgeCurve` holds an edge's and `Curve3` holds none |
| What `Surface` is | geometry, but one variant is a record | geometry in every variant: description, fit, window |
| Projection from a dual | meets an empty field; the base earns | crosses as itself; the base's slot earns |
| Inclusion at `Interval` | cannot be a `Surface<Interval>`; a second image type whose approximating case is the spec; the volume, clearance and chart lanes take that type | a `Surface<Interval>` like any other |
| A face moved by an isometry | a named carrying door on the surface replaces `map_approx`'s constant closure | the slot's certificate is carried by the body's move, with the edges' |
| A surface with no body (handed to a lane, a fixture) | certified by type if it exists at all; a fixture must run the fit | uncertified geometry; "certified" is a fact about a body |
| Ratified text | none changes | OFFSET-DESIGN's representation changes |
| Cost if wrong | a permanent two-type split in every lane that reads surfaces at `Interval` | some code holding only a `&Surface` that relied on "approximating implies certified" loses it silently |

Why I lean S2: it is the edge's arrangement exactly. A carrier is to an edge as a fit is to an approximating face: the geometry is one thing, and "it lies within tolerance of what it describes" is a fact a body earns about it. And since nothing reads the bound off the surface, S2's cost has no known instance; the type's own doc already says the validator re-derives and a lane refuses rather than trust the stored record. Why it is only a lean: I did not enumerate every holder of a bare `&Surface`, and S1 costs you no ratified text. Both are reversible.

Either way the other four bare fields (turn, locus, a row's certificate and support) need the same answer, or "no certificate at a dual" stays a convention.

### The sentences that differ (point 1, now closed)

| (what, pair) | my first shape | agreed shape |
|---|---|---|
| stored record, `f64 → Interval` | compiled; no caller, no sentence | does not compile |
| proof types (`Proposal`, `Held`, `Along`, `Bisected`, `Advance`), dual → base | no trait; a private view beside it | the same private view. They are a door's working state, not stored records, so they derive nothing |
| geometry, `f64 →` a dual (constant, zero tangent) | compiled | compiles only if the target list names it |

The last row is the one detail left on point 1. Import embeds a file's carriers into a generic scalar (`step-import`, `spec.carrier.map_scalar(Embed)`), and a skin embeds its path. A file's numbers depend on no document variable, so the sentence exists and the target list should include a dual over an admitted base, as `UnitVec2::lifted`'s does. The other report's list names `Interval` only. Not a ruling for you; DL5.2 already governs it.

What a caller writes, in both reports alike: `surface.value_view()` for a selection at a place; `copied_out(body)` at a finish; one inclusion call with the target as a type parameter in a lane or in import; never a closure.

## For the orchestrator

**Does my recommendation wait on a build?** No. M2 (seal the three closure doors and compile) sizes the work and finds whether import reaches the poison arm at `Dual<Interval>`; it decides nothing between states. The other report's count over the dual corpus would confirm what the types already show (a dual's edge can hold `Some(CertifiedTurn)`); it does not choose between S1 and S2.

**Your reading of where we stand:** correct, with one change. "A: no ratified text changes" holds for S1 only if the lanes' second image type is accepted; that is the trade to put to Ev, not "ratified change versus none".

**The other report's sentences, checked.**
- True: `value_view()` is the inherent `map_scalar` (`geom::places`); `copied_out` uses `ValueChannel` only; `ApproxSurface::certify` takes any closure and `map_approx` hands it a constant; `rounds` is read only to be carried.
- False: "an edge's and a row's certificates are `T::Carries`" (the row's is bare); "(b) one certificate is typed differently" (five are bare).
- Not checked by me: that tier 3 at `Interval` refuses every approximating face (`ApproxLaneUnsupported` exists in `finish.rs` and `replace_face.rs`; I did not trace when it fires); that DL3's sentence was approved on PR 8350 (commit subject of `6a085222d7` is consistent; the clone is shallow).

**My own first-round sentences, corrected.**
- "`EdgeCurve<T>` has the field at every `T`": the field exists, but the edge's `certificate` is `Uncertified` at a dual. Withdrawn as stated; the table above replaces it.
- "No reader reads the offset certificate off a surface": now read properly; holds for bounds, with the three copy/compare readers named above.
- "About sixty Interval-read sites": still from a file-name filter, not re-counted.

**Not checked.** How an `ApproxSurface` comes to exist at a scalar other than `f64` (the fit returns an `f64` net); whether a dual body's rows are populated (`PcurveCache::certify` is bounded `Decide`, which a dual meets, so by type it can be); every holder of a bare `&Surface` that might rely on an approximating surface being certified. The last is the one reading that could move me from S2 to S1: if such a holder exists outside a body, S1.

**To file, whichever state wins:** the four bare certificate-kind fields on edges and rows (turn, locus, row certificate, row support) as one row beside the offset one; the other report filed only the offset certificate.
