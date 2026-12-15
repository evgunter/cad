one-exact-dyadic, ruling D: I've stopped at your item 3. Readers of the six-term body exist whose results change inside f64's range if the body takes the dot-of-cross form. Head 86d6ab9f0c, which carries your merge, pulled.

THE READERS OF `triple_product`, traced:
1. `geom_core::exact::line_side`. It reads the sign of the last component and `is_finite`. Any form gives the same sign. Only `None` moves, and you've ruled that it should.
2. `geom_core::exact::harmonic_belly` (exact.rs ~529), shipped: `big_b = triple_product(axis, u_ref, n).scaled(b).compressed()`. Its readers use components:
   - `f64::harmonic_belly` (real.rs ~2953) reads `parts.map(|e| e.estimate())` and `squares.estimate()`;
   - `Interval::harmonic_belly` (interval.rs ~919) reads `enclose_expansion(&e, 0.0)`, which folds the components into an interval one by one (interval.rs ~1799).
3. topo `props/quad_lane.rs` `exact_polygon_volume` (~448), shipped: it sums triple products into one expansion, then folds its components into an Interval and divides by 6. topo's props rows pin volumes by `to_bits`.

WHAT I MEASURED. A probe compared the old six-term expansion against the dot-of-cross one over 200,000 random draws, each scaled by a random b and compressed, as `harmonic_belly` does.
- The values are exactly equal, as they must be.
- The components differ in 4,908 draws, 2.5%.
- The estimates of x and x·x matched in all 200,000. That is empirical, not proven.
- An enclosure folded from different components can have different bounds for the same value. So `Interval::harmonic_belly` and topo's polygon volume would move their interval bits inside f64's range.

So (3) as written moves results in range. The two halves of D can be separated:
- (D1) The door: `line_side` decides past overflow by `det3::<Dyadic>`, and refuses only a non-finite coordinate. That doesn't depend on the body's form, and I'm doing it now on the six-term body.
- (D2) The form, which is the cost. Three ways to go:
  - (a) Keep the six-term body. harmonic_belly and quad_lane stay bit-identical; mesh pays +20–40% (the table I sent).
  - (b) The dot-of-cross body everywhere. Mesh is back to main's speed; harmonic_belly's interval enclosures and topo's volume enclosure move by ulps, with possible re-baselines of topo's bit-pinned volumes. I haven't run that yet, so it's unmeasured.
  - (c) Dot-of-cross for `det3`, with `triple_product` keeping its six-term expansion code. Fast and bit-identical everywhere, but the expansion's form becomes a second body, which your one-body rule forbids.
- My recommendation is (a) now: one body, nothing in range moves. File mesh's interval-tier cost on the quadratic-cost item as the measured +20–40%, with the fix named there: decide mesh's corner predicates first on a Shewchuk-style f64 filter, which is cheaper than its interval.
  - If you'd rather have mesh's speed, (b) needs a run of topo's and geom-core's suites to see which pins move, and I'd bring you the list before re-baselining anything.

Which, (a) or (b)?
