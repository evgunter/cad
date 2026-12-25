# Fix list: PR 10940, the lowest point on a link

The review is `briefs/reports/review-pr-10940.md`: APPROVE-WITH-FIXES. `f64` and `Dual<f64>` hold everywhere it looked, bit for bit: 2,040 segments beside the base, and 19,008 readings beside an independent oracle. The freeze at `4fd74e3c7a6` ends with this list; work on the PR's own branch. PR 10905 is on main.

## Before the merge

1. **At an enclosure a plateau's tangent holds both its ends' motions** (finding 1, demonstrated). DESIGN `[scalars]`: "At an `Interval` the tangent encloses the subdifferential." The base's `T::min` hulled the tangents of candidates tied in value; the head forms the tangent of `kept`, the first of them, alone, and on a block's corner reads `[1, 1]` where the answer is `[-1, 1]`.
   I would settle it together with S2 and finding 6, by one fold where there are three: each candidate's offset with its own envelope tangent (its admissible pieces', or its own piece's), then `T::min` over the candidates that can be the least. `T::min` keeps the first of a tie at `f64` and hulls at an interval, so the answer at `Dual<f64>` is the one you have, and there is no `kept` to agree with. Where the least is a point, only the candidates of its value need reading. The whole then goes through `found` once, least and root together. If that costs a dual more than it is worth, say what it costs, and keep to the smaller mend.
   Take the reviewer's three rows from `scalar/review-link-lowest` (`c752594b542`). They ran in a probe, but the branch's own spelling was not built. The plateau row is red on the frozen head.
2. **No arm that says "never" hands something out** (finding 5). `d.unwrap_or(c.d)` and `.unwrap_or(least)`: with a panic in their place all rows and the whole dump pass. The first would let out the root's own tangent, which the doc says cannot happen. Fail loud there, in this crate's idiom.
3. **The doc of "Its derivative"** (findings 2, S1, S4). "A root's own tangent never reaches the least" is false where the root is no point, and that arm is right, so the doc is what changes. Rewrite the paragraph for somebody who wants to know what tangent they get: at a point, one piece, a kink, a tie; over an enclosure; from a candidate that refused. One rule and then its cases. "Share" for `λ` alone.
4. **The guards that no row holds** (finding 4). After 1 there may be fewer: re-run the three mutants on what is left, and pin or remove each.
5. **The body's "What moved"** (findings 3, 7). `Dual<Interval>` narrowed at a plateau, and is mended. At `Sym<Interval>` over a box readings moved, for the better: two segments that refused now read, one enclosure is tighter, and a drive over the crossing ridges' gap certifies a leaf that it did not. Say that and the counts as measured, there and in the row file ("6 to 26 a call"). A row for the leaf if it costs under a quarter second; else the body says that none holds it.
6. **`FOUND_CALLERS`** gets `Link::lowest_on`, and `found`'s doc the sentence it owes (S5): a caller may hold the root fixed where the value is a least over it, since the envelope's derivative is the same.
7. **A dated note in `docs/K-REPORT.md`** by the earlier one of its kind: `link_offset_tie` loses the readings that only picked a tangent.
8. **S3:** the row's title says "and its tangent its own", and it asserts `is_finite()`. Assert the tangent, or change the title.

## Beside it

9. **Finding 8 is not yours to mend, and has to be written down.** A sensitivity at contact with the wrong *sign* today (a block and a ridge in its face, both turned by 1/9: differences +1 both ways, reported −1), on main as well. ATREST's `work/atrest/an-f64-dual-tangent-carries-left-and-right-slopes.md` names the sites as a kink to come. Add a dated note from SCALAR with the document, the two readings, "48 of 400 turned corners", and the cause; leave its priority to them.
10. S7: the two BOXFINISH rows that list `link_offset_tie` escalations. If the documents are quick to run, say on each whether they still escalate; else leave them, and say so in the report.
11. S6, S8: yours to judge. S9 not here.

## Then

Merge main. Type-check `topo`, `sweep`, `editor-core`; the link's rows, the gap and clearance rows, `topo`'s fast set; clippy, the gates, the doc gate. Report the head, and what you did otherwise than this list says. I read the delta and merge; this closes `work/scalar/places-held-at-t-re-enter-through-from-computed.md`, so write its closing section and set it closed in the last commit.
