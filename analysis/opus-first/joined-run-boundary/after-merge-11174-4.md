# The rule "on the plane at both ends of the cell": the fixture

I put the rule into `38a672ecf` behind a switch (`dives_in` out, each cell's two ends asked to be on the plane), and ran it against that head and `e3f2b080819`.

**The case I described is real, but one thing I told you was wrong: the old commit does not build it.** The rule costs unions against your present head, and not against `e3f2b080819`.

**The fixture:** a bar's ridge rests in band on a brick, rising, and leaves over its side. A second brick, flush with the first, then takes the side away. Eight poses, five orders; and the same with a lower second brick, where the side stays. 80 unions of three.

| | refused at 1e-9 | of them, built by the head |
|---|---|---|
| `e3f2b080819` | 40 | 40 |
| `38a672ecf` | 0 | none |
| the same with the rule | 16 | 16 |

- **All 16 are flush, with the ridge rising,** in every order that joins the bar before both bricks are in. Two orders end in `CarryRefused { Carried(A), Stale }`; the two where the second brick meets the bar first end in `ResultInvalid { StaleContactDeclaration { EdgeFace } }`.
- `e3f2b080819` refuses each of those 16 too, for reasons of its own (`CurvedPierceUnsupported`, `ResultInvalid`). So by your measure, "one that `e3f2b080819` builds is a finding", this is **a note**: PR 10816 won these, and the rule gives them back.
- **Ordinary or not:** the ridge starts half an ε off the plane and 30 to 100ε from the side. That is a near miss.
- The rule refuses 16 more than the head at the other two ε as well: 26 against 10 at 1e-6, 16 against 0 at 1.37e-12. I ran the old commit at 1e-9 only.

**What would keep them:** let the carry drop a record whose edge and face no longer rest by the rule, where the side that bounded it has gone. The gate would need the same: in two of the orders the refusal is the result's own.

**The rows under the rule:** of 138 (the planar lane's, and the census's own tests and records), one goes red at each ε: `a_record_that_an_edge_touching_a_face_at_a_point_lies_in_it_is_stale`, at its last line, which asks that a ridge at a sine of 0.09 does rest. The rule changes that on purpose.

**Not run under the rule:** the chains, the angled crossings and the row for A. That they close is by arithmetic only. I would run those first on the real head. The question about a record that lands on one pair and goes unrecorded on a second is not looked at.

The probe is `rv10_side_gone.rs` on `splice/review2-11174-extra-record-row` (`b5a981a74`).

Started 21:24 UTC, ended 21:42 UTC, 2026-12-25. Tokens, up to just before this message: 7,295 output, 11,560 cache writes, 2,812,078 cache reads, 9 uncached input. I'm resting until you send the next head.
