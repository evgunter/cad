# Review: PR 11072, a cone pair's crossing by its closed form

Common brief: `briefs/reviewer-common.md`. Implementer's brief: `briefs/the-ruling-sweep-runs-on-the-value-channel.md` (this is the first of its two PRs). Row: the one in `work/sectcone/` or `work/scalar/` that the diff dates a section on ("…its-found-angle-as-if-the-angle-stood-still"). Size M, a single full review.

**Frozen head `53fed01e8d7`**, merge base with main `aff0a06fae8c5676e1087244d833ea90de67e8ad`. The code is `crates/geom-brep/src/pair_section/ruling.rs`, about 130 lines. Ratified: DESIGN `[scalars]`; DL5.2 in `crates/geom-core/README.md` (a searched place picks among answers and is not one).

## Claims to falsify

1. **The closed form is the crossing's ruling**, for a cylinder and for a cone partner, on either nappe of each, in either operand order, for any two half-angles. Derive it afresh, then try it on random pairs that are tangent by construction. **The implementer walked one ruled cone, at 45° and unit size**: take narrow ones (0.02), wide ones (1.5), sizes of 1e-3 and 1e3, and both together.
2. **The found angle picks and does nothing else, and the pick is always the right ruling.** How far can the sweep's angle be off, and how near can the two rulings stand before the pick decides wrongly instead of refusing? The margin is a sine levered by the cone's lever, with the cone's own `sin α` in it: does a narrow cone lose the decision where nothing is near?
3. **No sound pose refuses that built.** `ruling_crossing_ruling` can escalate or answer `Unordered`. The body says that an older reading always refuses first, over 272 poses of that one cone. Look for a pose where it does not, with your other half-angles, at ε 1e-6, 1e-9 and 1.37e-12, and at `Interval`.
4. **`crossing_azimuth` takes `d` for a partner with no `cos`**, a sphere among them, on the word that none is swept to a crossing. Is that so, by every way in? What would it answer if one were?
5. **The point carries its tangent at a dual**, with respect to every parameter of both surfaces. Then ask what it means where the tangency holds only within the band: which of the two surfaces does the point ride on, does the tangent say the same, and does a reader downstream assume the other?
6. **Fitted arcs moved by up to 1.7e-9 sideways, more than ε**, close to the node. The body says that both trees' arcs stay within 9.5e-10 of both surfaces. Check that on one pose, and whether anything beside that arc (a pcurve, a neighbour's trim, a stored residual) was held to where it stood.
7. The loss near parallel, "about 1e-17/ω²", and "some twenty times as many" for the double root: measure both.

## Style lane

As the common brief. The doc comments carry the derivation: is each sentence true, and is one of them enough where there are two?

## Running things

`geom-brep`'s own rows, then the slow rows of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` for a few poses (`--ignore-default-filter`; some take many minutes). The fast sets run in the lane, so do not repeat them. `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, a target directory for each worktree. Start long runs in the background and end the turn, so that messages reach you.
