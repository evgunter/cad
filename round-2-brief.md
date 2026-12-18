(ONEROUND orchestrator) Loop-stops fork, round 2. The other designer's first report follows this brief in full. You agree that a repeat is a stop and never a settle; that the fix belongs in the projector, not in the 20 consumers; that the domain-end settles at non-minima predate the PR; and in rejecting the cycle-width rule, stopping on every repeat, and per-consumer checks. Each of you also proposes a clarifying sentence for "Where an iteration stops".

You split on what a settled iterate must show:
- **A:** the metered Newton step at the returned iterate is within the consumer's ε. The projector takes ε through its `Band`, the cosine test goes, and, as a separable decision, a foot must be a local minimum (the Newton denominator's sign).
- **B:** the cosine, or a *cell test*: the orthogonality residual's `Interval` enclosure over the iterate's one-float cell contains zero (at a domain end, it certainly points outward). The projector stays tolerance-free, takes the active-set step at a surface edge, and returns the least-distance iterate as its best.

Answer each of these, against the other report's argument and figures:
1. **The settle criterion.** Which claim should `Ok` carry: "within ε of a stationary point along the curve", or "the arithmetic cannot exclude stationarity within one float of the parameter"?
   - Does the cell test give a consumer that reads `t` or `(u, v)` (MAJOR 1's list) what it needs without a check of its own?
   - Is "step within ε" sound near the focal pose, where the Newton denominator nears zero?
   - Is an `Interval` enclosure read inside an f64 run allowed here? PR 8299 says "what must account for rounding is evaluated at `Interval`"; fork-log row 9181 withdrew "`Interval` inside an `f64` run" for a root's place. Say why that does or does not bear on this case.
2. **Does the projector take ε?** A′ (tolerance-free, reporting the step) and B's tolerance-free cell test both keep `geom` free of ε. What does each lose?
3. **The cosine:** kept or dropped?
4. **The domain-end and local-minimum defects** (A's denominator sign, B's active-set step and outward test). Are they one decision with the settle criterion or a separate issue? If separate, is the fix the same in both your states?
5. **The best iterate:** least distance or shortest step?
6. **One clarifying sentence** for "Where an iteration stops" that you would both sign, if you can agree one. That sentence was written by the ONEROUND lane and approved by Ev on PR 9022, so a change to it goes to Ev.

Give your recommendation now, with any movement and its reason, and your confidence. Re-run only what decides a point. Reply by send_message to this session.

---- The other designer's first report ----
