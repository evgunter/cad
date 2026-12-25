# Two units: a cone pair's crossing by its closed form, then the ruling sweep on the value channel

Rows, both on PR 10894's branch (`scalar/a-place-enters-as-a-place-2`, `6e67de5c895`) until it merges:

1. `work/scalar/a-cone-pairs-crossing-is-stored-at-its-found-angle-as-if-the-angle-stood-still.md` (P2);
2. `work/scalar/the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points.md` (P1).

Their parent (P1) is `from-computed-claims-a-zero-tangent-at-a-dual.md`. Both rows were written by the lane that read `crates/geom-brep/src/pair_section/ruling.rs`, and each states its unit: read them whole. Common brief: `briefs/implementer-common.md`. Rule: `crates/geom-core/README.md` DL5.1 to DL5.3. Two PRs in this order, since the crossing has to leave the sweep's cell first; each letter M, tier SINGLE. Branch `scalar/a-cone-pairs-crossing-by-its-closed-form` from PR 10894's head with PR 10875's head (`7d0e6e64f13`) merged in; merge their fix passes as they land.

**First, for both: which tracker row, page or commit says why it is as it is?** If one gives a reason that these rows do not answer, tell me before you build.

**The crossing.** The row has the closed form for a cone against a cone, a cylinder and a sphere, and what it leaves open: parallel axes, which two of three conditions are used, and the third that it did not check. What it asks of you:

- *Which conditions, and why.* The conditions agree on a tangent pair and not on one that is tangent within the band, so the choice moves the stored point within the band. Say which choice keeps the point nearest both surfaces, or which reader needs it on one of them, and measure it against the point that is stored today.
- *The found angle is a selection* and only picks signs. Look for a pair where two signs are both in reach (an axis in the common tangent plane, `r` near zero, the apex near the node), and say what is read there.
- *`f64` values move.* List the goldens that do, by how much, and compare a body built over a crossing from end to end: the same faces, edges and verdicts.
- *At a dual* no body reaches it today. A row that differences the closed form itself, at two step sizes, for each partner, is the evidence.

**The sweep.** `Cell`, `Iv`, `V3`, the `Ruled` lanes at `T::Value`, the ends by `from_place`, and the two public fields at `Point3<T::Value>`. No reader found needs the tangent: check each again as you change its type, and follow the marks that go. At `f64`, nothing, to the bit. At `Sym`, a place becomes a number where it was an unknown: count what moves.

`pair_section.rs`' `witness` is another lane's (`scalar/a-search-hands-out-what-it-found`, `briefs/a-search-hands-out-what-it-found-with-its-tangent.md`): leave its function alone.
