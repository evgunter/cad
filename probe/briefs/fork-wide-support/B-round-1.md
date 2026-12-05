## For Ev

**Recommendation (likely).** Keep the dependence in the expression `Sym` already carries, and read it wherever a value is consulted: every sign decision, and every validity check. Do not add a second, first-order copy in the value channel. The ratified sentence names a door, not a method: "a read over a box may use any certified enclosure of the value's expression over the box". The expanded normal form is one such enclosure. A first-order (affine) enclosure computed from the same expression at the read is another, and is probably the main one. Which one runs is an engineering choice made on measured leaf time. Re-spelling sites for the box's sake stops. `Real::chosen_point`, already on main, comes to you to be ratified or removed.

**1. Where the dependence is carried.** One finding moved me. On the tour's first drive the normal form decides 0 of 37,294 undecided margins; a first-order reading decides 23,144 of them. So my first report was wrong to tie the read to the normal form. The read should use the best certified enclosure of the expression, and first-order belongs behind the door.

What did not move me is carrying that dependence in the value channel:
- **It is a second copy kept in step by hand.** The affine coefficients would duplicate what the expression holds exactly.
- **It ends a guarantee everywhere.** Today the box interval contains each member's own `f64` result. A first-order channel gives that up for every value, where the door gives it up only where it is used.
- **It changes ratified behaviour.** E12 says the box run's numbers are plain `Interval`'s, bit for bit; that would no longer hold.

The value side's strongest case is width introduced upstream, in values that a construction consumes rather than reads. Taking the cases in turn:
- **A stored value that is read later** (a root that becomes a vertex). Its width is only cost. The later read re-encloses from the expression, and each `sqrt` or root atom is enclosed from its own argument's expression, so the width the value channel accumulated is not inherited. Unchecked: whether this catches PR 7724's held spelling that was 5.6× wider (measurement 3 below).
- **An input to a selection** (`min`, `max`, a clamp). Choosing the branch is itself a read, so it gets the same enclosure. `sym/signed.rs` already encloses forms to pick a `Select` arm.
- **A value made invalid by width alone.** Whenever the value channel reads invalid, the read re-encloses from the expression, and that enclosure checks its own domains. About 35,000 of the tour drive's undecided asks are of this kind and today reach no reading at all.
- **An input to an iteration** (a seed or bracket for polishing). Neither answer reaches it. The result is an opaque unknown at `Sym`, and only a parametric existence proof over the box (E12's named frontier) gives it dependence on the parameters. An affine seed still produces an opaque root, so the value channel does not help here either.

**2. A choice read off a value.**
- **Main has already crossed your PR 7155 line.** `chosen_point` turns an enclosure into an `f64` (its midpoint) and back into a `T`, on every scalar. It has no gate and no list of call sites. It merged without coming to you (PR 7659, 12-01; PR 8270 today). That is in substance the `place()` projection the PR 7835 designers rejected.
- **What makes it valid** is a contract stated in its doc and enforced by nothing: the caller must get the same answer whichever point of the enclosure is chosen.
- **What you need to see, either way.** Either you ratify it: one sentence in the geom-core README's re-entry clause (DL5.2), saying a choice may be read off a value as a constant only where every point of the enclosure answers alike, plus a gated list of call sites with each one's argument. Or it comes out, and the face anchor finds another route.
- **The ray's need for it has shrunk.** The tilted-cut loss I left uncited, and another report cited for the fixed line, was the record holding the reader's route, not the ray. What remains is DESIGN `[scalars]`: a free choice should not vary over the box. That is a semantic reason, not a reach reason. Whether the ray also needs a fixed line to read wide boxes waits on measurement 1.
- **`T` or a place with no accessor.** I now lean towards the place: it cannot be stored or compared. That holds only if the anchor can be re-posed onto it. If not, `T`. (unsure)

**3. Cost, not defect.** Agreed, with the line stated as a test a reviewer can apply to a new site. Shrink the box: does the excess width of the reading (beyond the true range) shrink in proportion?
- **Yes:** it is cost. Subdivision cures it, and the site is left alone unless `f64` conditioning needs it re-posed anyway.
- **No:** it is a defect. Either the true range lies inside the band (only an exact cancellation decides it), or the enclosure is unbounded or invalid at every positive width (an arm read outside its region, a divisor reaching zero).

Separately, a free choice that varies over the box is a defect whatever its width, under `[scalars]`. One caveat (unsure): in a box of many dimensions every halving multiplies the leaves, so cost turns into budget refusals. That is the read-side door's job, not the sites'.

**4. One final state.**
- **Reads:** every read at the box scalar meets the value with a certified enclosure of its expression over the box, for sign and for validity alike. The method sits behind the door.
- **Not built:** no new scalar; no site re-spellings except where `f64` conditioning requires them or a site is a defect under the test in §3; the row of about 25 more offsets.
- **Iteration:** values found by iteration are E12's frontier; nothing pretends to reach them.
- **Choices:** `chosen_point` is ratified or removed; the ray waits on measurement 1.

Confidence: the expression side, with a door that does not name its method: likely. The question in §2 is genuinely yours.

## For the orchestrator

- **The commissioned set is right.** Measurements to add or sharpen:
  1. **The ray.** In the side-reader measurement, the riding ray read through the first-order door should reach the fixed ray's widths. If it does, PR 7835 closes, and `chosen_point` keeps only the anchor. If it stops short only at the winding sum, the fixed line comes back for that.
  2. **Invalid margins.** Report the count that decide under first-order behind the door, not under the form alone.
  3. **PR 7724's spellings.** With the read-side first-order reading on, revert PR 7724's `meet_readings` and its read-once spellings, keeping the root clamp, a case-(b) fix. Certified mass and leaf time must stay unchanged for these to be removed. Any loss should name the select atom or iteration responsible.
- **Corrections to my first report.**
  - Cancellation is not what the tour's undecided margins need; correlation that does not cancel is, so the normal form alone decides none of them.
  - The tilted-cut mass loss was not evidence about the ray.
- **Owed regardless of the outcome:** a row for `chosen_point`'s missing DL5.2 text and its missing call-site gate (owner ONEHOME). It merged without Ev and crosses PR 7155's line.
