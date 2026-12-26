# Review: PR 11343, a torus's cover census reads a face by what measures it

Tier: **single, full**. It changes which reading a census of tier 3 rests on, and a
wrong count passes a turned body with a wrong volume.

- Branch `scalar/a-torus-face-of-arcs-is-counted-by-its-closed-form`, frozen head
  `1ba9d8716bb`, base `3bdb6d134bf`. Its lane was given no brief file beyond the PR's body.
- Code: `torus_claim` in `crates/topo/src/props/quad_lane.rs`, `EnteredFaces::counted`, and
  check 7's use of it. Ratified text: `crates/geom-brep/README.md` on the cover count.

## Claims to falsify

1. **No turned body passes tier 3 that main refuses**, at `f64`, `Interval`, `Sym` and over a
   box. Try faces that the closed form reads and the lane does not, the reverse, and
   regions that mix the two.
2. **The two readers give one area.** The closed form run at intervals encloses the face's true
   area, and so does the lane's entry: compare them, and both with an independent value,
   over random bends, partial tubes, and faces with one edge that is no arc.
3. **No bare `f64` reaches the count** as an exact number at a scalar that rounds.
4. **A census that refuses still refuses its region.** Check 7 skips a region only where
   check 6 counted it. Look for a path where `counted` is set and nothing was counted.
5. **No sound body is newly refused.** By a generator of poses, and not by the suite.
6. The new `// bounds: quadrature` marker's reason is true of `torus_claim`, and the class that
   it cites is ratified for what it does.
7. The sphere's census has neither the fault nor the opening.

Mutants of your own: the closed form's area taken bare; `counted` always true; the lane for
every face; the closed form for every face. Known: PR 11325 changes what the same census does
with a remainder of zero, and is not in this head. Also the style lane, PR body included.
