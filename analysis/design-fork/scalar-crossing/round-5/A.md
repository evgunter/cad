The slot state can make it unrepresentable, but only with one shape. "The slot holds an optional certificate" is not enough.

- **The shape.** The slot gets a third variant beside `Described` and `Pending`, say `Approximated`. Its private fields are the approximating geometry and a `T::Carries<OffsetCertificate>`. At a certifying scalar that is the certificate itself; at a dual it is empty.
- **`Described` must not accept an approximating surface, by type.** Its payload is a surface type with no approximating variant: the seven exact kinds, so `Surface` splits into those plus the approximating case. Otherwise `Described(Surface::Approx(..))` is exactly the uncertified face, and the only remedy is a run-time refusal at the slot write. That is a check `[unrepresentable]` asks us not to rely on.
- **With that shape, "an approximating face at a certifying scalar with no certificate" does not compile (likely).** It is the edge's arrangement. `EdgeCurve`'s certificate is `T::Carries`, and its only constructors certify.
- **What it costs:** the split enum, so a reader that wants "any surface" takes a view over both. Most `Surface::Approx` match arms already read the fit and treat it as a spline (round-3 reading), so the view is cheap.
- **Fallback if Ev rejects the split:** it stays representable, and the finish catches it. Under O5 a face with no certificate whose support is bit-identical is simply derived. A missing certificate never yields a wrong verdict, only one grid's cost. The promise then weakens from "no uncertified approximating face" to "no certificate is read off a support it was not derived on".

**Doors that put an approximating surface on a slot at `4cc574df47`:**
- `topo::replace_face`, the offset mint: about line 2611, `.map(Surface::Approx)` after `OffsetFitLane::fit`'s `mint`, which is `geom_brep::approx_offset_surface` and so `ApproxSurface::certify` with the real certifier. It certifies.
- `topo::copy_out`, `approx_earned`: `ApproxSurface::certify` through `lane.remap`. It certifies, at `f64` only, and is refused elsewhere.
- `topo::transform::map_approx`: `ApproxSurface::certify(spec, |_,_,_| Ok(certificate))`, a constant certifier. It carries, and does not mint. In the slot state this becomes the isometry carry door of the `Approximated` variant.
- `geom_brep::approx_offset_surface_at`, which returns `Surface<f64>` (`#[doc(hidden)]`): it certifies. I did not trace whether any slot write uses it.

**Not checked:** every door that copies a `Surface` value from an operand's slot into a new body (boolean face moves, the `⊔` graft, Euler face inserts that take a surface argument). They pass on whatever they are handed. Under the split, each would have to move the `Approximated` variant whole, which the compiler enforces. Today, any of them could place a `Surface::Approx` obtained by a value view or an inclusion. I did not find one doing so, but did not read them all.
