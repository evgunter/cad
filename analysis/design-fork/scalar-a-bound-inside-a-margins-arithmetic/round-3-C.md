DESIGN ROUND 3: a bound inside a margin's arithmetic

I no longer hold one settled point as written: D4's sign "end by end" (see E4). Nothing run this round; all by reading, at `ecde92b78`.

## E1. Build `Interval` through the read door now, named as the interim. **Moved, on what to build; held, on the final state** (`likely`)
- **Fact 1 decides the final state.** Over a box the lane computes at the pair. So `Interval` cannot be written up as where these lanes belong, only as fact 2's interim.
- **What moved me is rounding, which I had missed.** At `f64`, `Held<f64>` rounds to nearest, so a stored "certified upper bound" could fall below the bound. My round-1 run shows the gap: the outward `Interval` result stands up to 8.7e-9 of the band's zero above the `f64` reading, and never below it. A final form at the run's scalar has to say how a point scalar rounds outward. The hull (`twin_span_hulls`) faces the same question, so the parked row should answer it once for both.
- **The cost of waiting:** no verdict either measurement shows. The hull loses first, or `d` read through the door is enough.
- **How to build it:** write the fidelity, drift and lever arithmetic once, generic over its scalar, with the sign question passed in, as `Meters::over_at` already does. Closed-form lanes use it at `T`, net and fitted lanes at `Interval`.
- **What the parked row throws away:** the door lifts of `d`, the chart's scalars and `v_reach`, and one choice of scalar. **What stands:** that function, `envelope: f64`, and E4's doors. Building `Held` there now would throw away less, but would store a number that is not a bound at `f64`.

## E2. `Held` records whether a bound went in. **Held** (`likely`)
- **There is a caller with no bound, and it is not check 4: `ReachBounds`.** Its points and caps are readings on every analytic face, and a spline face alone brings a bound. The same fold serves both (`SineReading::least`, `folded`, `below`), and `wedge_of` and the seam gate read it for all faces.
- With "never final", every in-band wedge between analytic faces would lose its finality once those arms are `Held`. `Allowance`'s doc gives the price: a true near-coincidence is "split to the drive's budget and reported as a spent one".
- B's objection is that `Held` cannot know its shape. It need not: with no bound in it, it is an ordinary margin under the ordinary rule; with one, it is not final. If the builder keeps analytic arms out of `Held` altogether, "never final" is the simpler rule and I would take it.

## E3. The ends: `Option<Ends>`. **Moved, on B's argument** (`sure`)
- **B is right about two bare `f64`s.** A refused enclosure's ends are ordinary numbers, so the report would show a plausible volume with nothing behind it, or need `NaN` again. With `Interval` the refusal is there, but only for a reader who asks the decoration.
- **`geom_core::Ends` is already the type for this.** Its doc: "holding one is holding the proof that the value was asked", and "It has no arithmetic". A refused enclosure hands its reader `None`. That keeps B's refusal, and my reason against `Interval` (nobody computes on a report).

## E4. A bound answers only the side it bounds, and the margin's door says so. **New position** (`sure` on the rule, `likely` on the doors)
- **The rule:** an upper bound past the band shows nothing, so it is undecided and splittable. `[tolerance.recourse]` (iv) already requires it.
- **It has to be the door, not the verdict at the site.** `edge_nurbs::upper_bound` shows why. It already knows the rule ("an upper bound shows no miss, so it is neither a definite refusal nor an ambiguity") and answers `KernelLimit`. But it decides through `decide_reported`, so the record holds `Positive` where the witness holds `Zero`. `classify_replay` settles a failed node whose record turned, whatever its error says. So correct handling at the site still reads as a flip.
- **Doors:** `Margin::at_most(x)` answers `Zero` or `Negative`, `Margin::at_least(x)` answers `Positive`, and each is otherwise undecided and never final. Both take an `f64`; a `Held` that is a one-sided bound goes through the same two.
- **A third door for an enclosure, and here D4 changes.** `Margin::sign_of(closed)` plus `[q_lo, q_hi]` must be *one* decision: `Positive` if the low end is, `Negative` if the high end is, else undecided. End by end records two verdicts. Over a wide leaf the low end reads `Negative` where the witness's read `Positive`, which is a false turn. With one-sided doors the unhelpful end would escalate on every sound body. `own_sum` takes the hull today for this reason ("one verdict at every scalar"). So: one more `Allowance` term, holding both ends. A claim adds its `change` to them, rounded outward.
- **Callers of `Margin::bound` and `bound_of` outside tests:**

| Caller | Bound | Today |
|---|---|---|
| `ssi/certify.rs`: limb 2's `sup`, `hull_limb`'s bound, `chart_domain_limb` | upper | **wrong side**: past the band is `CertificateLimb` |
| `edge_nurbs::upper_bound` | upper | right error, **wrong record** |
| `Positivity::positive_bound`, `hull_sector`'s `tube_lo` | lower | **wrong side**: not positive is a definite `SectorRefused` |
| `read_loop_tube` | both ends | **wrong side**: a straddling piece is a definite `OffHalf` |
| `closure.rs`'s `JunctionExcess`, `classify_len_as` (face extent) | both ends; lower | asked again on the other side; **the first record may still turn** (not traced) |
| `spline_trim/loops.rs`; `measured_miss`; the break `floor`s in `ssi/certify.rs` | lower | right: a definite answer is a shown gap or miss |

- `envelope_verdict` uses `Margin::of` today; it joins the first group the day it moves to `bound`.
- **One exception to keep:** limb 1's `MissMeter` floor. Its `Zero` means "no miss shown", and limb 2 then decides. Through `at_least` it would escalate on every good edge, so it keeps a door that can answer "not shown".
- The existing callers are their own row. This unit should add the doors and use them for the envelope and the volume. **The run that would settle fact 4:** A's translated pair in a document, through the drive, at `w = 1e-2`.

## E5. The words, and Ev. **Held: (a), nothing to ask** (`likely`)
Row 1, second column:

> stays a bound, and so does what is computed from it: it is decided, or stored as an `f64`, and never becomes a `T`. It answers only for the side it bounds, so an upper bound past the band shows nothing. *Today's means:* a margin carries it, as its allowance or, among several readings, in a type whose only exit is a margin; a stored one is computed rounded outward, each `T` operand read through the read door

The second sentence is new on this page and not a new decision: it is `[tolerance.recourse]` (iv) said of a bound. "Through the read door" is true of E1's build and stays true when the lane goes to the pair. The PR body should cite 7155, 8421, 9181 and `[tolerance.recourse]`, and name `Interval` in check 4 as 8421's interim, linked to the parked row.

---

DESIGN ROUND 3, ADDENDUM: a bound inside a margin's arithmetic

Written after your two extra facts, which crossed my round-3 report. They change E4's means. E1 stands, with less to throw away. E2, E3 and E5 are unchanged. By reading only; nothing run.

## E4. The rule stands; the door already exists. **Moved on the means** (`likely`)
`k_stats::straddle` takes a lower and an upper bound on *one* quantity, each decided. Where they disagree it records one escalation, spanning both and never final. It has about a dozen callers besides `net_bound_refusal`.

- **I withdraw the claim that handling at the site always reads as a flip.** `classify_replay` reads a node's escalation log *before* it asks whether the record turned. A straddle is on that log, so the leaf is split, although the upper bound's `Positive` is recorded too. `edge_nurbs::upper_bound` alone records no escalation, so it is still exposed wherever its caller does not add the straddle, as `net_bound_refusal` does. I did not trace its other callers.
- **I withdraw the new `Allowance` term, and D4's "end by end" stands as settled, on one condition.** Decide `sign_of(closed).less(-q_lo)` and `.less(-q_hi)`. If they agree, that is the sign. If they differ, the answer is a straddle and never one end's verdict. If either is in band, its own escalation stands. That covers the false turn I raised: a wide leaf's `Negative` low end comes with an escalation.
- **I withdraw `at_most` and `at_least` as doors with decisions of their own.** A one-sided bound is a pair whose other end is what is known without it. `net_bound_refusal` already does this:
  - an upper bound `x` on a distance is the pair `(0, x)`: this is the envelope;
  - a lower bound `x` with nothing known above is `(x, f64::MAX)`: these are the sector and lever floors.
- **What to build:** one helper beside `straddle` that takes the two ends, decides them and answers the sign or the straddle, so that no site matches on the pair by hand. The envelope decides its upper end first and asks for the pair only when that does not clear, so a passing row records what it does today.
- **My table of callers stands as the list to visit**, with the straddle as the remedy. In `read_loop_tube` the two ends are already in hand. Limb 1's `MissMeter` floor still keeps its "no miss shown".

## E1. `Interval` through the read door as the interim: **held, and cheaper**
Once `bracket_read` at `Sym` is the door's reading, the ordinary lift is the right one, and the interim needs no special lift for `d`, the chart's scalars or `v_reach`. Two consequences:
- **Order:** land this after `readreach/one-view-of-ends`, or call `door_bracket` by name until then. With today's plain bracket, my round-2 run has `d` as wide as the box.
- **The hull gains too.** `twin_span_hulls`' net is lifted by `read_brackets`. If that lift goes through `bracket_read`, each control's own bracket gets the door's reading. That does not restore cancellation *between* controls and frame, unless the twin's controls are already formed in the frame at `T`, as `framed_net` does. In that case the moved-frame refusals that A and I measured may go away. I have not checked the lift's path, and it is worth re-running those two cases on that branch.

E5's text needs no change: "it answers only for the side it bounds" is the rule, and the straddle is its means.
