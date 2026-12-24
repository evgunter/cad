# Unit: the last three numbers that enter a scalar with no tangent of their own

Parent row (P1): `work/scalar/from-computed-claims-a-zero-tangent-at-a-dual.md`. Its end state is Ev's (PR 9223): a quantity whose derivative is zero may say so, and otherwise a dual "should not have fake zeros in the first place". Once no call is owed, `from_computed` comes off the dual by type. Other units take the other marks (below). These three belong to nobody:

1. `crates/geom-brep/src/carrier_net.rs` `carrier_span` (row `work/certread/census-rows-whose-bracket-read-re-enters-the-scalar-are-filed-as-payload-or-selection.md`, its second bullet);
2. `crates/topo/src/pcurves/mint.rs` `computed_foot` (the parent row's two sections on it);
3. `crates/geom/src/curves/periodic_nurbs.rs` `restated`, the two asked ends of a periodic view (row `work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md`, INLANE's; its other sites are not yours).

Common brief: `briefs/implementer-common.md`. Read DL5.1 to DL5.3 in `crates/geom-core/README.md`. Branch `scalar/the-last-numbers-with-no-tangent` from `origin/main`. Letter M, tier SINGLE.

**For each: what is the number?** A place that the code picked, a constant, a selection, a solved value that the body stores, or a value that moves and has lost its tangent on the way. Trace it from where it is made to every reader, at each scalar that can reach it, and let the answer pick the door:

- `carrier_span` lifts a bracket's ends back into `T`. Who reads the span, and would an `f64` pair or the value the bracket was read from do? At a dual, can anything reach it?
- `computed_foot` is Newton's `f64` answer, checked by a probe of the whole candidate iso line. The solved-value door (Ev, PR 7176: one door admits an `f64` candidate by the check at `T`, only for a value that the body stores) takes a number by its own check, or a net by its certificate. A line that a probe admits is the same thing with a third kind of check. Build it as that, if it is that; if the foot only picks *which* line is tried, and the line kept is built from something else, it is a selection or a place and needs no door.
- `restated`'s ends are what the caller asked for, in `f64`. If they were read off an edge's parameter that lives at `T`, the end that is true is the caller's `T`, and the view should take it. See who calls (`view`'s callers), which of them hold a `T`, and what taking it costs them. If that is much more than this site, do the least that is final here, and say on INLANE's row what is left.

**A stop:** if a number is a new kind that none of DL5.2's rows names, or a ratified sentence would have to say something else, tell me before you build.

## What may move

At `f64`, nothing, to the bit. At `Sym`, a number that was an opaque unknown may become readable: count what moves in the symbolic suites and say whether it is right. At a dual, for each site a row that differences a reader's tangent, or a compile-fail row that a dual cannot get there. `scripts/gates/from-computed-sites.sh` loses the marks, and its count goes down by what you took.

**Then say on the parent row what is left** of its list, by mark and by who has it: `lever-arms` (branch `scalar/held-is-arithmetic-over-a-bound`), `a-bound-a-sym-identity` (`scalar/a-bound-answers-the-side-it-bounds`), `projected-hull` and `volume-bracket` (two units after those), the places (PR 10875 and its second), `f64-data-left` (PR 10817). Do not close it. You may **draft the closing step**, `from_computed` off the dual by type, on a scratch branch, to learn which calls that a dual can reach the marks do not show. Report that list: it is worth more than the draft.
