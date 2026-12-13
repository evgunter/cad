**It can be made unrepresentable, to the same strength O2 has today, and the agreed state should say so.** O2's promise is by privacy: `ApproxSurface`'s fields are private and `certify` is the one constructor. The slot takes over exactly that.

**The shape.** Today the slot is `Pending | Described(Surface<T>)` with a public payload (`topo/src/geometry.rs`). In the slot state it has three cases with private payloads: pending; a surface of any other kind; an approximating surface together with `T::Carries<OffsetCertificate>`. Two constructors: one takes a surface and refuses the approximating kind (a single match, in the slot's module); one takes the spec and a certifier and stores what the certifier returns. Readers get the surface back as plain geometry. So "an approximating face at a certifying scalar with no certificate" cannot be built outside that module. It is not unrepresentable by the `Surface` enum alone, since the enum is closed and has the variant; if you want it by type with no match, the slot needs a "surface that is not approximating" type, which does not exist today and I do not recommend adding.

**Who may put one on a slot, at `4cc574df47`.**
- `topo::replace_face::mint_offset`: `lane.mint(base, d, tol)`, which is `geom_brep::approx_offset_surface` → `ApproxSurface::certify` with the fit's own certificate. Through the certifier. (read)
- `topo::copy_out::approx_earned`: the base's `offset_fit_lane()` → `ApproxSurface::certify`. Through the certifier. (read)
- `topo::transform::map_approx`: `ApproxSurface::certify(spec, |_,_,_| Ok(certificate))`, a carry dressed as a certification. In the slot state this is a third, named constructor: a slot and an isometry in, the moved slot out, certificate carried. Not through the certifier, by design. (read)
- Any door that copies a face's slot unchanged from an operand (a Boolean, a gather) copies it whole. I did not trace how surfaces are transplanted between bodies. (not checked)
- `geom/src/surfaces.rs` near line 1925 builds one with a constant closure; it sits beside a fixture literal and looks like a test, but my filter did not confirm it. (not checked)
- No hit in `step-import`, `sweep` or `editor-core` constructs one. (search only)

**What catches a breach if one existed anyway:** the finish. A slot whose surface differs from the support its certificate was earned on derives it again (O5), and a scalar with no fit lane refuses the face (`ApproxLaneUnsupported`).
