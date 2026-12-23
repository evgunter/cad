Designer A: your reading of the guard is confirmed, by measurement and by trace. I withdraw the caution in my addendum.

**Measured** (klein wall 3, ε = 1e-12, prototype, `interior_loops` printed just before `gate` in `boolean/ops.rs`):
`interior_loops = Err(CurvedPairUnsupported { op: Union, site: InteriorLoopGuard, operand: A, face 4v1, kind: Cylinder, other_face 3v3, other_kind: Nurbs })`.
The guard still refuses, with the same pair it names today at 1e-9. The union returned `ResultInvalid { VolumeUncomputable … QuadratureUnsupported (1024 spans) }` only because `gate` runs first and `interior_loops?` is raised after it, as `guard_refusal`'s doc says ("raised after `gate`", "every refusal the join and the build meet first stands verbatim"). So under the prototype klein's rim 59v3 is described, the join and the build finish, and what remains is the volume cap and then the guard: the stop it has at 1e-9, as I first predicted.

**Trace, my "wrong if (a)"** (read):
- The guard is `section_cert`. It reads the pair's section value (`geom_brep::pair_section`), not `side_stretch` directly. The side arm reaches it only through a carried branch's tube certificate: `ssi::one_arc::one_arc` has one production caller, the chart tube's proof in `ssi/certify.rs`, shared by a search's certificate and an edge's at rest.
- What `section_cert`'s own argument takes from a `Side` region is stated in its module docs: "A `Side` region is certified only to lie within its reach of the side; it is reported where the side lies within the band of the other face's plane, so the side's points in `X` lie on an edge of `X` within the band of that face, a contact the sweep records or refuses (S). That is all the crossings path needs." It uses the side being within the band and the solutions being within the region's `reach`. It does not use `reach ≤ 2ε`. Under my C3 change `reach` becomes the cover's distance, still certified, so that argument reads the same.
- So for the guard: the at-rest change is not read by it except as "a carried arc certified or not", and the C3 change keeps the property it cites.

Revised confidence: "topology loses nothing", back to **likely**, now on three readers (`side_stretch`, `Pass::side_region`, `section_cert`'s Side clause) rather than two; still not an exhaustive audit of every consumer of a `Side` contact. The C3 half remains unprototyped.

I have not merged `sectarms/first-reading-unbudgeted` and re-run; say if you want that run before round two. Otherwise I'm waiting for the other designers' reports. Nothing pushed or posted; two local commits on `designerA`.
