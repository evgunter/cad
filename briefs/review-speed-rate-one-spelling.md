# Review: PR 8748 (embedchart/speed-rate-one-spelling), frozen head 22cb7ab95d

One reviewer. Discipline: `briefs/review-common.md`. Row: `work/embedchart/a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate.md`, as rewritten by the PR.

Scope, as ruled: no change to speed_bound's tightness. The change is three parts:
1. `ProjectedImage::rate_box` refuses `OutsideDomain` past a net's domain.
2. The iso-arc g′ bounds have one spelling (`rate::iso_arc_g_rate`), bit-identical to the old values wherever the end ratios are positive.
3. The row is rewritten to its residue (P2, owned by TESSLANE's chord budget).

Check:
- **Past-domain soundness.** Test both directions: a span on the domain is still read, and a span past it refuses. Is "the pieces end where the domain ends" true for every net image the mint states? Confirm the lane's `reduced` argument (`topo::injective`, `fn rate` / `reduced`): no certificate read can ask past the domain. Name any other `rate_box` reader outside injective, and say whether the new refusal reaches it.
- **Bit-identity.** Is it real? Re-run the speed/rate rows, and try a few randomised arcs against the old closed form (`git show origin/main:crates/geom-brep/src/pcurve_cache/speed.rs`). The lane reports mutant M3 survives on value rows (the speed door's own spelling restored). Decide whether the bit-for-bit row closes that gap, or whether a row is missing.
- **The NaN-ends change.** Today, opposite-sign end ratios give a NaN skew, the f64 max fold skips it, and the result is a bound below the rate. The PR now refuses `NonFinite`. Did main ever yield a bound below the true speed there, i.e. a soundness bug on main? Which minted images can carry such ends?
- **The filed P3 row** (`projected-and-general-chart-box-past-a-nets-domain-boxes-only-the-domain`): confirm the shape it describes, and check that the certificate is unexposed.
- **Tracker.** Lint passes, the row's residue is accurate against the Step 1 evidence, and there are log lines on TESSLANE and PCERT.

Report the verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES) via send_message to "@parent". Push probes only to `embedchart/speed-rate-one-spelling-review`. Don't merge.
