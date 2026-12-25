# Review: check 4's envelope is a bound, stored as the end that was decided

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. **The PR holds two others that are not yours to review**: `scalar/held-is-arithmetic-over-a-bound` (at `96372c2a080`) and `scalar/a-bound-answers-the-side-it-bounds` (at `6b385b3831c`). Yours is the unit's own commits, `471901921b5`, `981f655596b`, `9b545e39d2a`, `866d9219706`, `c838644ab8c`, `d9f20936d92` (`git diff 38d2e339dbf 9b545e39d2a` is the change before the merges), and what the two merges settled: `git show --remerge-diff 26d48722dd1` and `dcfcfd5a7a4`.

Row: `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md`. Implementer's brief: `briefs/check-4s-envelope-is-a-bound.md`; the decision it builds: `briefs/fork-bound/decision.md`, points 3 and 5. Rules: `crates/geom-core/README.md` DL5.2; DESIGN `[scalars]`, `[tolerance.recourse]`.

**In one line.** `PcurveCertificate::envelope` is an `f64`: what is computed from a hull's bound is computed in `Held<T>`, decided once as an upper bound, and stored as the end that was decided.

## Claims to falsify

1. **At `f64` and `Interval` nothing moves**, to the bit, over the corpus and the fast sets of `geom-brep`, `topo` and `sweep`. The author compared this on the change alone, before the bound lane was merged. What runs now is the merged head: does it still hold there, on hull-bounded envelopes above all (728 verdicts at `f64` and 218 at `Interval` of those compared)?
2. **The number stored is the end that the verdict was given on, "and never more than the band's zero".** So a record can say `1e-9` where the bracket says 0.012 to 0.024 (twenty records at `Sym`, zero by identity). Is that end a bound on the residual, in every case and at every scalar, or only what the verdict was allowed to show? Every consumer adds the stored end to something (`quad_lane`, `measured_allowance`, `one_record`, `certify`, `edge_nurbs`, `boxes`, `cover`): find one for which a too-small end makes a certified number false. This is the claim that matters most.
3. **The decision and the end are read from one form.** `Margin::held(envelope).upper_bound()` decides; the record is made later, by `PcurveVerdict::certificate(band)`. Can a reader get the record of another band, or a record from a verdict that was not a pass? What does a held number that contains no bound do (it may be final), and one that contains a bound in a term multiplied by zero?
4. **At `Sym` every sign is the same, and what refused before certifies now.** A pair moved along its axis certifies up to a box of 1e-1, where the base refused from 1e-3. Certify is the dangerous direction: take such a pair, sample the residual over the box, and see that the stored end holds everywhere. Then a pair that is truly off by 2ε, moved the same way: does it refuse?
5. **An envelope passes or is open**, on every lane. Does any lane still answer that a residual is exceeded on its envelope alone, and does any go round the verdict?
6. **`projected_envelope` is reached at a dual**, through the pair's door on the value channel, and nothing false comes of it, "since a hull's bound is never a `T` there". By type?
7. **The new P3 row** (`a-measured-chart-window-is-widened-at-t-by-an-f64-bound`): one `from_computed` mark is new. Is it the page's *place*, bound or data, is no dual able to reach it by its bound, and is P3 right?
8. **Two rows were re-stated** because they read a bracket off the stored envelope. Does each still fail for what it was written for? And look for a third that now passes emptily.
9. **The rows would have caught it**: store the plain bracket's upper end; store the lower; decide at `T`; drop one hull term from the held sum; let `certificate` ignore the band.

The style lane is the other half: two ways to an envelope now (at `T` where no bound goes in, `Held` where one does). Is it plain at each lane which one it is and why, and is the door's doc enough for someone who writes the next lane?
