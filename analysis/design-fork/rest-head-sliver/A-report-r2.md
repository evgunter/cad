REST-HEAD-SLIVER R2 A

**I accept B's round-1 final state with one change to item 2: where the feet of a piece are themselves a curve the kernel has, the stop is cleared by the feet's own distance to it; `dist(piece, stop) − height` is the bound everywhere else.** Today that first case is a straight piece over a plane, whose feet are a segment. Everything else in B's state (the three strata, items 1 and 3, the Ev answer, the sibling as one placement with three outcomes, the build order) is mine as written.

## Why the change: a case one bound decides and the other does not

B's reason for dropping the tighter cover is that the height-fattened piece "loses at most one height of clearance, which matters only within about a band of the stop, where neither spelling decides anyway". Both halves are off.

- **The loss is not one height.** For a foot at in-plane offset e from the stop and a piece at height h, the piece's 3-D distance to the stop is √(e² + h²). The bound is √(e² + h²) − h, which is about e²/2h when e is small against h.
- **Something does decide within a band of the stop: stratum 1, the boundary edge.** It holds a piece while √(e² + h²) ≤ level. The surface stratum must take over before that ends, or the head stops in the gap between them.

With stop error m and level L, the hand-over works as follows:
- **Height-fattened piece:** the surface stratum starts at √(e² + h²) > h + m. There is a gap whenever h + m > L.
- **Feet's own distance:** it starts at e > m. There is a gap only when h > √(L² − m²).

At a stop with a certified error (m far below ε) both gaps sit within m of the level, which is under the model's precision, so the two bounds agree. At a stop cleared at the band (m = K·ε = 1e-8, L = 1.1e-8) they do not:
- the height-fattened piece leaves a gap once h > 0.1 band;
- the feet's own distance leaves one only once h > 0.46 band.

**Worked case.** An edge leaves a vertex beside a band-error stop, rising 0.3 for each unit its feet move off the stop. When its feet are 1.05e-8 off the stop, it is 3.2e-9 high.
- Stratum 1 holds it to e = 1.05e-8.
- The feet's own distance clears the stop from e = 1.0e-8. The two overlap, and the head goes on.
- The height-fattened piece clears only from e = 1.27e-8. Between 1.05e-8 and 1.27e-8 nothing decides, the head stops, and a valid body refuses.

So for rise-to-offset ratios between about 0.1 and 0.46 the looser bound refuses what the tighter one certifies.

This is a property of the final state, not of today's fixtures. Band-error stops are every tangent-intersection edge (the fillet junctions this question came from), every edge of a moved body, and every edge at `Sym` and `Probe`. Raising the trim-error row narrows the first two and never the third. I argued this from the closed forms and did not run it.

## Why it costs nothing B was avoiding

B withdrew the capsule because it needed new segment-to-arc floors and a bound on how far curved feet stray from their chord. The change above needs neither. A straight piece's feet on a plane are a straight segment, which is a line piece like any other, so its distance to a stop is read by the same edge-against-edge distance (`NearRun`'s low end) that reads `dist(piece, stop)`. It is the same reading at height zero. Where the feet are not a curve in hand (a curved piece, or a curved carrier), B's bound stands unchanged.

It is one argument in `cell_region` and one distance reader, with the tighter set used where it is available, which is where `[one-way.readings]` puts a tighter construction.

## If the orchestrator prefers B's text unchanged

That state is coherent and decides the taper and both junction shapes. Its cost is the band-error window above, which would then belong in the trim-error row as a known refusal of valid bodies, with the worked case as its fixture.

Confidence: the hand-over arithmetic, sure; that the feet segment reads through `NearRun` with no new arm, likely (read from its doc, not built). Nothing run this round, nothing pushed.
