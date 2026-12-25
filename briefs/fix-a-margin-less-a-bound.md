# Fix pass: PR 11066, a reading less an upper bound answers one side

The review is `briefs/reports/review-pr-11066.md` (APPROVE-WITH-FIXES, on `4e136560f48`). Its main result is yours: over 120,000 posed points no answer changed side. I read each finding below in the code.

## In this PR

1. **F1. The red row in `geom`** (`on_carrier/rows.rs`, `a_carrier_past_the_box_reads_a_point_on_it_conservatively`): `CarrierEscalation::Gap` for `Straddle`, and its doc with it. The answer is the one that the body announces. Then sweep for the class, S2: a row or a sentence that still says "straddle" or "definite" where the reading is now undecided. The review names three (`curve_face/rows.rs`, `arc_held_rows.rs`, `one_record_rows.rs`).

2. **F2. `within_eps_along` hands `straddle` its two bounds the wrong way round, and the door panics.** `near` is the margin plus the reach, so it is the upper bound. The arm can be reached only with that one decided above the other, so it panics each time that it is reached. No row runs it. Swap them, and add the row that reaches it: (gap, along) of (0, 11.5ε) and (6ε, 5.5ε), through `corner_apart` too. The pair itself stays two one-sided questions, as your row says; only the order is wrong. The fault is older than your PR, and it goes in here since your row calls this function sound. Then say from the code what the largest reach is that a caller hands it (a corner's crossing, a carrier's foot): a shallow foot's reach is about twice the escalation (F1's row poses one), which would be enough.

3. **F3. `OneRecordRead::OnRecord` over a curved edge** (`one_record.rs`, `boundary_pieces` with `gap.at(&piece)`): a cover's range is a bound from above, and past the band it is told as "stands definitely off it". The same as the two that you mended one line up. A vertex and a line's two ends are measured, so they keep their definite answer: the piece says which it is.

4. **F4, F5 and S4 are one thing: a reading that is only a bound has no name of its own.** `ClassReading::InBand` now holds two states, told apart by `Indeterminate::in_band`, which is wrong at an enclosure scalar. Give the bound its own variant (for example `Bounded`: "the cell's only reading is a bound from above, and it is past ε"), made where the bound is read and not worked out from the margin. Then:
   - the display and `refusal` match on it;
   - `worse` ranks it below a measured reading in band, so that the cell named is one where something was measured;
   - its sentence claims what the bound shows. The two clauses that the unread arm has already ("the record it would keep cannot be read against every cell the act moves", "the reading's reach, not the input's geometry") are true of a bound, so take those. **Write no new recourse.** `CLASS_LEVER` stays, and where its first half is false (two equal nets with one vertex slid along: there is no gap to tighten ε below) say so in one line on the row;
   - "the falsifier" paragraph above the enum speaks of the arms: make it true.
   Python's binding census (`carried_refusal_payloads_…`) reads this enum: run it.

5. **S1 and S3.** The row file still lists `CellOnRecord`, `bound_within_eps` and `decide_lengthened` as open, and three open rows cite `bound_within_eps`, one `EndGap`. For another program's row, one line that says what replaced the name.

6. **The body**: F6 (an ordinary gap in band, read at a foot with any reach, is now told as an enclosure), and claim 3's loss (a displacement between two coaxial cylinders is the distance itself, and is told as a bound now). The results sections that are owed.

## Not to be done

F7 (a negative length): every caller passes a norm, and the doc says so. S5 (`upper_bound` drops its far side whatever went in): one line on the row, since the means exists (`decide_measured`).

## Before it merges

Main is ahead and the PR conflicts: merge it in. Then the fast sets of `geom-core`, `geom`, `geom-brep`, `topo`, `sweep` and `editor-core`, clippy, the gates and the binding census, on the merged head. Run `geom` first: it takes little, and it would have shown F1. Push to the PR's branch, and send me the head. I read the delta myself.
