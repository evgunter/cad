## For Ev

**Recommendation (likely).** There is one scalar crossing, and it never carries a certificate. Three things make that true in the code:

1. **A crossing is a named map of scalars from a closed list, and the walk over a record is written once.** The list is the sealed `Lift` that already exists: the value channel `T → T::Value` (a dual's base point), the constant embedding of an `f64`, and the enclosure read `T → Interval`. The one walk is PR 8523's derived `MapScalar`. `OverScalar::map` and the inherent `map_scalar` on `Curve3`, `Surface` and `Pcurve` stop being separate functions: they become that walk under its one name.
2. **Geometry holds witnesses and crosses as itself. A record holds certificates and crosses as its spec, which the target certifies.** `Surface::Approx` is the one place a certificate sits inside geometry. Move the `OffsetCertificate` off the surface enum onto the body's surface slot, as an edge's certificate sits on `EdgeCurve` and not on `Curve3`. Then `Surface` crosses as itself everywhere, `SurfaceImage` and the carrying `ApproxSurface::map_scalar` go, and no certificate can ride a crossing because no crossing type holds one.
3. **A pair of scalars with no sentence is excluded by the bound.** The closure-taking `map_scalar` on `UnitVec3`, `RigidMotion` and `Frame` goes; they cross by the sealed list only, and the run-time arm ("debug assertion; a release build answers the frame poisoned") goes with it.

Only item 2 is a new decision for you: it changes the representation OFFSET-DESIGN ratified (`Surface::Approx` = description + fit + certificate). Items 1 and 3 apply `[unrepresentable]` and DL3 as they stand.

**Terms.** *Witness*: a fact a geometry type holds about its own numbers (a direction is unit, a frame is a rotation, a radius is positive). *Certificate*: a bound earned by a certifier about a record's support (an edge's residual against its carrier, a fitted offset's sup-norm distance). *Spec*: a record's statement with its certificates left out, as a construction hands it to the certifying door. *Value channel*: the projection of the tangent bundle to its base, `Dual<T> → T`; the identity elsewhere.

### The premise, corrected

"Three spellings that disagree" is one walk and one disagreement, plus two things that are not crossings.

- **Spellings 1 and 2 are one function (sure).** `OverScalar::map` is implemented in `geom::places` as a call to the inherent `map_scalar`. `OverScalar` is not a second crossing; it is the type-level name "this geometry is a family over scalars", which `Real::view` needs so that it can borrow at a scalar with no tangent instead of copying.
- **Spelling 3 calls spelling 1 at every leaf but one (sure).** `MapScalar for Curve3`, `Pcurve`, and `Surface` call the inherent doors. The single divergence is `Surface::Approx`.
- **`EdgeCurve::carried` is not a scalar crossing (sure).** It is `T → T` under an isometry (`topo`'s `map_isometry` is its one caller). A residual is an isometry invariant, so the carry is the ratified rule "a certificate is carried by every door that keeps its support". It shares only the word.
- **The closure doors admit maps that are not crossings at all (sure).** Production hands them `fold_signed_zero` (an `f64 → f64` rewrite in import), `|x| x.lo()`, a midpoint, and `point(x).unwrap_or(NAN)`. These pick one member of an enclosure or rewrite a number; nothing about them keeps a witness. Two filed defects are this (a `UnitVec3` scaled off unit; a point inversion typed as a `RigidMotion`).

So the issue is evidence of two conflations, not of a naming problem:

- **The walk (apply a map to every number) is conflated with the map (which one, and what it preserves).** A crossing's meaning depends on the pair of scalars. The value channel is a homomorphism of the arithmetic, bit for bit (DL1), so every witness crosses unchanged. The constant embedding into a dual over `f64` likewise. `f64 → Interval` is not: a rounded entry read as a point encloses itself, not the real it rounds, so a frame crosses as the enclosed polar factor of its entries. `f64 → Dual<Interval>` has no meaning for a frame at all, and today that is a run-time arm.
- **`Surface` means two things.** Seven variants are geometry; `Approx` is a record (geometry plus a certificate). The inherent door treats it as geometry and carries; the trait treats it as a record and returns a different type (`SurfaceImage`). Both are compensations for the same misplacement.

### What a crossing promises, per pair (the signature claim)

| pair | numbers | witnesses | certificates |
|---|---|---|---|
| `T → T::Value` | the value channel, bit for bit | carried (same arithmetic) | none crosses; the base earns (DL3) |
| `f64 → Dual<f64>`, `Sym<f64>` | constant, zero tangent | carried | none crosses |
| `T → Interval` (`T` holds a bracket) | the bracket | from an enclosure, carried; from `f64`, re-read as an enclosure of what the entries round | none crosses |
| any other pair | no sentence | excluded by the bound | — |

A stored reading (an edge's clamped view of a periodic carrier, a turn) is derived from the record, so the target derives it; it is not crossed. A reach (how far another admissible candidate may lie) belongs to the admit door, which PR 8523's successor already took off the map ("no map on a proposal").

### Does anything need a carried certificate? (the question before "when is it safe")

No production reader I found reads the offset certificate off a surface that crossed (likely; one grep, see the measurement). The Interval reads (about sixty production sites in the volume, clearance and chart lanes) evaluate the surface. The value view exists to evaluate at a place and return a selection (DL5.3). The type's own doc says the validator re-derives and never reads the stored record. So the carry serves no one, and where it is carried `f64 → Interval` it states a bound about the source beside geometry that is now an enclosure: the thing `[scalars]` forbids ("a certificate is built at the lane scalar").

### The answers as final states

- **A (lean): items 1 to 3.** True afterwards: one walk, one name; a certificate type has no crossing and no crossing type holds one; a frame cannot be built off its mints by a map. Still possible: a caller picks the wrong lift from the list (each is named for its image, so it reads wrong at the call). Consequence: the surface slot becomes the record that certifies an approximating face; a reader that wants the bound takes the body, as an edge's readers do. Reversible: yes, the certificate can go back on the enum.
- **B: keep the certificate on `Surface::Approx`; the crossing carries it only where the support is bit-identical** (value channel, constant embedding) and has no image `f64 → Interval`. True to the ratified carry rule in letter. But the Interval lanes read approximating faces, so they need a second path for exactly that variant; the special case survives and moves. I do not recommend it.
- **C: PR 8523's head.** Two behaviours under two method names. Nothing is silently picked any more, and nothing says which a new caller should want.

### Ratified text

- OFFSET-DESIGN's representation of an approximating surface changes under A (your call).
- `geom_core`'s `RigidMotion` "Crossing scalars" text says a cross-kind map "fails a debug assertion, and a release build answers the frame poisoned". `[unrepresentable]` says the bound excludes it "and never by a check at run time". The later, general clause wins; the module text is re-worded with the code. I could not trace who wrote either sentence: the checkout is shallow.
- DL3's "the one scalar map every stored record derives" (signed text, commit `6a085222d7`) stays, and A is what makes it literally true.

## For the orchestrator

**Not checked, or assumed.**
- Nothing was built or run. Provenance by `git log -S` failed: the clone is shallow and every hit is a graft merge. Treat my "ratified" labels as the docs' own headers.
- "No reader reads the offset certificate off a surface" rests on one grep for `certificate()` near approx/offset (hits: `copy_out`'s comparison, one `transform` test). **Measurement M1**: list every production read of an `OffsetCertificate` field reached through a `Surface` or `ApproxSurface` (not the fit door's return). None, or only readers that hold the body: A. A reader that holds only a crossed surface and needs `hull_sup`: B, or A with that reader handed the slot.
- The "about sixty" Interval-read sites and "157 production call sites of 898" come from a crude filter (files not named tests/rows, text before the first `#[cfg(test)] mod`); fuzz and fixture files are in the 157.
- I did not read `copy_out.rs` past its module doc, `Pcurve::map_scalar`, `PcurveCache`'s impl, the profile crate's closure maps, or how an edge is attached at a dual. DL3 says "a dual's edge carries no certificate" while `EdgeCurve<T>` has the field at every `T`; if a dual's edge is really a spec, `EdgeCurve` is a second type meaning two things and the hand-written drop in `restated_spec` is its compensation. Worth one look by whoever implements; I left it out of the Ev section as unverified.

**Measurement M2 (decides item 3's scope).** Bound `Embed` to targets of `f64`'s witness kind, make `UnitVec3`/`RigidMotion`/`Frame::map_scalar` take a sealed lift, and compile. The failing sites are the non-crossings; each wants a named read (`LowerEnd`, `CertifiedPoint`, `point_value`, a signed-zero door in import). If a failing site is a generic-`T` `Embed` of a carrier with a frame (`step-import` `knot_split.rs`, `on_built.rs`: `spec.carrier.map_scalar(Embed)`), then an import at `Dual<Interval>` or `Sym<Interval>` reaches the poison arm today: a live defect to file under `f64-data-left-lifted-when-the-built-at-t-unit-closed`, not dead code.

**Errors or gaps in the brief.**
- It lists `EdgeCurve::carried` among cross-scalar carriers; it is a same-scalar isometry carry.
- It says the first spelling "carries the surface's `OffsetCertificate`" as a property of spelling 1; spelling 2 does the same, being the same function, so a dual surface's `value_view()` carries it too.
- `Lift`'s implementors also include `Bracket`, `CertifiedNoting` and the crate-private `Tangentless` (a closure wrapper behind `Real::view`, which under A is `ValueChannel`). I did not find "the slot dual's" implementor.

**Off the question.**
- `OverScalar` survives A only as the family name `Real::view` borrows through; its `map` should be the trait walk, not a second body. Not a decision.
- `MapScalar`'s module doc gives a sentence per lift but not per pair; under A the table above is that doc.
- `a-plain-build-carries-certificates-that-claim-less…` is about same-scalar carries and is untouched by this answer; it should not be closed by it.
- Sequencing only, no ruling needed: item 3 closes `unitvec3-map-scalar-takes-any-closure…` and `rigid-motion-map-scalar-carries-a-mirror…`, and `Stated` (the test closure lift) is the remaining open door, already filed on `storing-door`.
