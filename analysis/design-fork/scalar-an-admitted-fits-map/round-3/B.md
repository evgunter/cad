# Designer B: round 3, as delivered (2026-12-14, about 01:34Z)

Shown report A's round 2 by label (`~/.local/share/cad-work/scalar-fork-map-round3/report-A.md`), and asked what a value in `Admits` asserts, whether a lifted copy is a new value, and whether the open seam P1 changes what is sound today. Harness usage, cumulative: 282,562 tokens (round 3 alone about 29,731 tokens, 6 tool uses, 146 s).

## For Ev

**Recommendation (CHANGED from round 2): a lifted fit is not a new value at all. It is the stored row, as admitted, beside its whole number of periods, and each reader applies that number to what it reads. So lifts need neither a carry nor a reading.** (likely)

Terms: a *row* is the chart image stored on a half-edge. A *fit* is a row the fitted lane drew and its check admitted. A *wall* is a spline surface; it *closes* in a direction when its two ends meet, as at a tube's seam. A *sheet* is one copy of a closed wall's chart, a whole number of periods along; the *deck element* is that whole number. The *knot rectangle* is the wall's own parameter range.

**What changed from round 2.**
- **Dropped:** "a sheet-moved fit is a reading". Nothing should make a moved net.
- **Changed:** the typing answer. It is still a type parameter, but with two holders, not three.
- **Unchanged:** no carry; clone or fit again everywhere else; the target fits its own at another scalar; `admit` goes private and the admitting entry returns the held form.

**1. What a value in `T::Admits` asserts.**
- **The text says the second reading, enforced by the first.** DL5.2: "A caller cannot have the `T` without its check, so what the value claims is what was checked: … this curve serves." The claim is a statement about this net on this wall and edge. "A check ran" is how the type guarantees it. (sure on the text)
- **The history says the type exists for kind, not for provenance.** Before `[ev]` PR 8100 the sentence was only "the variants that hold one have no values at a dual". Commit `0b074a8afb9` named the type and added "Only the door that admits a proposal makes one". The agents wrote it; you adopted it. (sure on the diff; I could not read the PR's comments)
- **The code's readers rely on neither yet.** Nothing outside `geom-core` uses `Admits` at this head. Today's readers of a fit (`spline_trim::image_pieces`, clearance's `row_of`, the joint gap) read the net as a curve in the chart plane. None reads "a check ran". (sure, by search)
- **So:** the meaning is "this net's band is a proved allowance for this edge on this wall". The door is the only thing trusted to prove it. A carry would be a second way to prove it, by argument. That is coherent only if the statement is true of the moved net.

**2. Is a lifted copy a new value? In the body, no. In today's reader code, yes, and it should not be.**
- **The body stores the second candidate.** A row per half-edge and a joint element per half-edge. No moved image is stored anywhere. That is C4's "the row together with a deck element".
- **The reader code makes the first.** `Lift::read` builds a `LiftedRow` per half-edge: `pcurve` is the image moved by `Deck::apply`, and `lift` is the deck element beside it.
- **The code has already found the moved image lossy.** `LiftedRow` also keeps `stored`, the row's line before the move. Its doc says why: "the stored value is the one a mint placed, where the moved one is a sum". `stored_corners` re-applies the integer to that stored value with `Period::moved`. So for iso lines the code already reads "row beside an integer" and treats the moved copy as second-best.
- **For a fit the same holds.** A net moved at `f64` is the stored numbers plus a rounded product. It is not exactly the admitted net a period over.
- **If the lift holds the stored fit and the integer,** the fit is read exactly as admitted, and the integer is exact. Neither a carry nor a reading type is needed for lifts.
- **Readers that change** are those that take `LiftedRow.pcurve` as already moved and can meet a fit on a spline wall:
  - `spline_trim` (the trim chain: cut the stored net into pieces, then move the pieces);
  - clearance's `row_of` (move the box);
  - `chart_region`, `pcurves_rings`, `boolean/spline_known`, `props/quad_lane`, `replace_face`, `chord_join`;
  - the lift's own `joint_point`, `exit_point` and `entry_exit_points`;
  - the walk's joint decision (`decision.rs`), which moves a whole image to read one point; it evaluates, then moves the point.
- `mesh/trimmed.rs` also reads lifted rows, but refuses a fit today.

**3. The open P1 settles which is sound today.**
- Off the knot rectangle the kernel's wall is the boundary cell's polynomial extension, not the wall a period back.
- So the statement "the wall along this net lies within the band of the edge's curve" is **not true, in the kernel's own terms, of a net moved a period over.** It is true only of the stored net.
- The only true statement about a lifted fit names the stored row and the integer. A carried `Admits` would assert the statement of the moved net; today that is false on a curved closed wall.
- The round-2 "reading" does not assert it, so it is sound. But it still manufactures a value nobody needs, with the rounding above.
- The other report's caveat says the same: a carried fit's admission "is not true of what the kernel computes". I read that as deciding against the carry, not as a note beside it. (likely)

**What moved me.** Your second question. Both reports assumed a moved net has to exist, and argued over what to call it. C4 and the body's own storage say it does not.

**Is the other report's latest argument answered?** Yes, I think.
- It reads C4's "a lifted copy is the row together with a deck element" as "the moved fit is the same admitted fit".
- C4's words describe a pair, not a moved net. The pair is exactly what stays admitted: the row.
- Its typed carry (direction, whole number, period) is the right shape for an operation. But it is the operation the reader should apply to points and boxes it reads, not to the admitted net.

**Typing (CHANGED): two holders.**
- With lifts gone, the only reading left is clearance enclosing a net at `Interval`. That is local and needs no type.
- What remains is that the chart maps (`translate`, `map_affine`, the scalar crossing) have no meaning for a fit. Our own rule says to exclude such a case by the bound, not by a run-time refusal.
- So: `Pcurve` takes a parameter for what `Fitted` holds, with two values.
  - A row's image holds the admitted fit.
  - A stated image has no `Fitted` arm: descriptions, shared rows, and every image the maps accept or return.
- The maps exist only on the second. A row yields a stated image, or "this is a fit".
- The smaller alternative is one type with typed refusals, as the other report now prefers. It works; its fit arms are refusals nothing reaches. I lean to two holders. (likely, weakly)

**Worked example.** A lofted tube cut by a slanted plane; the loop crosses the seam.
- The body stores each fit as admitted, and the integer 1 on the rows past the seam.
- The trim reader takes a stored fit, cuts it into pieces, and moves the pieces one period.
- It sees `Fitted`, so it takes the band as its allowance.
- No moved net is made, and no door is asked about one, as C4 says.

**Ratified text.** DL5.3, after "Only the door that admits a proposal makes one": nothing maps one; a body keeps it as admitted or derives it again through that door; on another sheet of a closed chart it is read as itself beside its deck element (C4); the door's entry returns the value already held. C4 needs no change.

**One choice I leave open.** Whether closed-form rows also stop being moved in the lift (one rule for every row), or only fits do. Stated data may be moved freely, so both are sound. One rule is cleaner and would retire `stored`. I have not traced the analytic readers, so I do not rank them. Reversible either way.

**Confidence.**
- A lifted fit is the row beside its integer, with no carry and no reading: likely.
- The carry is unsound today on a curved closed wall: likely. Read from source; nothing run.
- Two holders over typed refusals: likely, weakly.

## For the orchestrator

**Where I was wrong in round 2.** I kept a moved net and only changed its label. I had cited C4 and still not read its "together with a deck element" as a representation. `LiftedRow`'s `stored` field and `stored_corners` were in the file I had already read.

**Evidence, by name.**
- `crates/topo/src/pcurves/lift.rs`: `LiftedRow` (`lift`, `pcurve`, `stored`), `Lift::read` (builds `pcurve` through `Deck::apply`), `stored_corners` (re-applies the integer to the stored line with `Period::moved`).
- `crates/topo/src/joint.rs`: `Deck::apply`. Its production callers are the two sites in `lift.rs`.
- `crates/topo/src/pcurves/decision.rs`, the spline branch of the joint decision: `sheet.clone()`, `shift_branch`, then `lifted.eval(entry_t)` into `spline_gap_closes`. That function compares two chart points through the wall's stretch bounds and does not evaluate the wall.
- `crates/topo/src/spline_trim.rs`: `chain` calls `image_pieces(&row.pcurve, …)`, which cuts a net into Bézier pieces in the chart plane. It does not evaluate the wall.
- Commit `0b074a8afb9` (`[ev]` PR 8100): the diff to `crates/geom-core/README.md` quoted in 1.

**P1's reach, as far as I checked.**
- No reader of a lifted *fit* evaluates the wall at lifted coordinates: `spline_trim` and the joint gap work in the chart plane, and `mesh/trimmed.rs` refuses a `Fitted` row.
- Not checked: `props/quad_lane`, `chart_region`, clearance and `replace_face` for wall evaluations at lifted coordinates. That question exists for iso rows too and is the P1's own, not this fork's.
- Still true from round 2: per the P1, the mint can state a seam-crossing side as one net that runs past the domain. Such a stored fit is admitted against the extension. That is a hole in what "admitted" means on closed walls. It is independent of this fork and worth a line on the P1.

**For the unit, under this recommendation.**
- `Pcurve::shift_branch` / `shift_branch_v` / `shift_along` lose their net arm for a fit by type. If every row stops being moved, they go altogether; `Period::moved` and `Period::times` on points and boxes replace them.
- `LiftedRow` gives readers the stored image, the deck, and helpers that apply the deck to a point, a box and a line. `joint_point`, `exit_point`, `entry_exit_points` and `coordinate_line` become those helpers.
- With two holders: `PcurveCache.pcurve` is the row holder. `EdgeDescription::Chart`, `StatedImage`, `SharedRow`, `EdgeDescriptionSpec`, `ChartImage::Image` / `Stated` and `RowImage` take the stated holder. `Body::stated_pair_image` and `derived_pcurve_of` currently clone a row into a "stated" slot and need the row holder, or an explicit "this is a fit" answer.
- Unchanged from earlier rounds: the fitted checks read the net, not a `&Pcurve`; `restated` fits again where the support moved; `map_isometry`'s `UNSTRETCHED` refusal of a fitted line row is a separate defect; `real::Unadmitted` and `solved::Unadmitted` clash by name.

**Not checked.**
- PR 8100's comments. The GitHub server did not connect; I have only the commit's diff. Report A quotes Ev there as expecting separate types that do or do not bundle the record, which is consistent with the two holders.
- That a fit with a nonzero deck element occurs on any corpus body.
- Nothing was built or run in any round.

**Housekeeping.** Read-only. No commit, no push. Scratch is unchanged: `~/.local/share/cad-work/scalar-fork-map-designer-b/` holds `files` and `log.md`. The worktree is clean.
