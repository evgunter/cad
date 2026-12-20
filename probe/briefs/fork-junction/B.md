# Designer B's first report (as delivered; "you" addressed to Ev re-worded as "Ev")

## For Ev

**Recommendation (likely): the junction's question and the read door's rule for invalid values both stay as they are. What changes is that a "place" stops entering the expression graph as an unknown.** Measured on the two-parameter plate: with that one change every junction margin reads Zero and none is invalid.

Terms.
- **Box value**: a value over a parameter box; each member of the box is one ordinary model.
- **Read door**: the one path (ERROR-DESIGN E12, built in PR 8459) by which a decision over a box reads a value through its expression in the parameters, not only through the interval computed operation by operation.
- **Invalid**: the operation-by-operation interval is no number. Here: `atan2` was handed a box that holds the origin.
- **Junction**: where one edge of a face's boundary loop ends and the next starts. On a cylinder its closure asks that the two ends agree: axial gap plus radius times the short turn about the axis between them, within 3ε.
- **Place**: a number the code itself chooses to evaluate at (geom-core README, DL5.2). The one here: before a curved face is measured, its cylinder's axis point is slid along the axis to the foot of the face's mean vertex, and over a box that vertex is taken at the midpoint of its bracket (`surface_anchored_at`, `anchor_step`). Any place gives the same axis.
- **Opaque node**: an expression-graph node that says "an unknown real, nothing known about it". It is what a numerically solved value becomes.

What is happening (measured unless marked).
1. **The premise I was given is wrong (sure).** The read door on main already takes an invalid margin: it re-reads the expression and requires every operation to be inside its domain at every member (`Domain::Checked`, `decide_sign`). So "what should a read make of an invalid value whose every member is defined" already has a built answer: read it on the expression.
2. **The door declines on this margin because of the place, not because of the angle (sure).** All 21 junction asks that stay invalid decline at two opaque nodes, and all 42 were minted by `anchor_step`. The slid axis point carries the place's two coordinates, the junction's turn is taken about that point, and the door treats an opaque node as having no enclosure.
3. **No member asks an angle of a zero vector (sure).** At every member the two ends sit a radius away from the axis, so the `atan2` is taken at about (0, R²): its best-conditioned point, at `f64` as well. The radius is decided at least Kε beforehand (`props_chart_axis_inside`). The box holds the origin only because the end and the axis point both move with the hole and the interval subtraction cannot see that they move together (the last clause is inferred, not measured).
4. **With the place entering as a constant, the junction closes (sure).** I changed one line in a scratch build (`anchor_step` returns a literal) and re-ran the plate with the sweep-leaf switch's box arm off: 440 of 440 junction asks read Zero, 90 of 90 loop-whole asks Zero, 90 of 90 loop-turn asks decide, none invalid.
5. **The plate still certifies nothing in its 16 leaves after that (sure); what stops it next was not measured.** This row is one of at least two blockers on that test.

Why this is the right final state.
- **An opaque node means two things today.** A solved value's number stands for a quantity that moves with the parameters and is not an enclosure of it; E12 says the door gives no reading there, and that is right. A place's number is the same real at every member, because the code computes with that one number for the whole box. Its enclosure is its point. E12's text already draws the line ("it gives none where the expression contains a value found by iteration"); the code does not, because both kinds enter through one constructor. Rule: **a number the code chose is a constant of the expression; only a number standing in for a moving quantity is an unknown.**
- **It is sound under Ev's choice (a) on PR 7852 (likely).** The leaf's claim is about the real margin. The turn between two points about an axis does not depend on which point of the axis it is taken about, so the margin's real is the same whichever place a member's own build would choose.
- **Its current means is open (unsure).** A plain literal worked in the measurement. The comment on `anchor_step` says the place is an unknown "so nothing re-values a reading at a place chosen at the nominal values". I did not establish what that protects, so the implementer has to: either it survives as a node kind of its own that carries its number, or a literal is enough.

Alternatives, and why each lost.
- **Read every opaque node on its value** (the earlier prototype, "A3", which certified this plate): unsound for solved values, as E12 says. The figures reported to Ev on PR 7852 as "validity read from the expression" were taken this way, so the built door does less than those figures on any body that has places or solved values.
- **Re-spell the junction so it asks no angle** (the tracker row's suggestion): rests on point 3's misreading. The same turn feeds the loop's winding count, which was invalid for the same reason, so the refusal would move one check down. E12 says no site is re-spelled for the box's sake.
- **Take no place at the symbolic scalar** (anchor at the mean vertex's own expression): the door could then read everything, but every read still made on the value alone (a measure's reported range, for one) would widen by the anchor's lever. It loses until those reads go through the door too (unsure).
- **Change nothing:** a two-parameter plate certifies nothing.

Ratified text. E12 needs no change for this row (sure). Its list of reads includes "a value's validity", and it does not say what an invalid value becomes once the door shows it defined at every member. The built answer is "undecided, or whatever the expression's enclosure decides". I would have E12 say that, since it follows from E12's sentence that the operation-by-operation interval "may settle a read, never leave one unsettled" (likely). That sentence belongs to the READREACH row that asks it. Provenance: Ev's own words on PR 7852 were "yes, assuming that there's not a better way to do the information flow there" and "(a)"; the word "validity" is in agent-written text Ev approved, and Ev did not speak to it separately.

## For the orchestrator

**Errors in the brief and the row.**
- "An invalid value never reaches the door" (brief), and "the door reads ... which an invalid value does not reach" (row, 2026-12-20): false. `Sym::decide_sign` calls `read::read` when the value is invalid; `read_in` takes `Domain::Checked`. The door declines; it is not skipped.
- "An `atan2` of a rounding-size vector" and "the two directions are the same at every member, so why ask an angle" (M22b, row): the value channel's `atan2` is where the interval dies, but not why the door declines, and no member's vector is zero. I did not re-measure the value channel's operand box. M22b's `[−7.3e-17, 3.7e-17]` may be one operand only, or the prototype's reading.
- The row's "second option needs no fork" should be struck: it does not close the row (the winding reads the same turn).

**How I measured** (HEAD `69edb32daf`, ε as the test sets it; scratch worktree, now deleted).
- Box arm off as the row describes: the `Interval` and `Sym<T>` arms of `AtRestPolicy` given the `f64` arm's `Leaf`, `TAKE_FINISHES`, `leaf_completed`, `leaf_assembled_completed`, `leaf_as_finished`, `take`. Receipt reproduced: certified 0, refused 16, splits 15.
- A print in `read_in` where an invalid value gets no enclosure, switched on only inside `require_junction_closed`: 21 asks, each with exactly two `SymOp::Opaque` leaves and no other decline cause. The walk from root: `Max(Sub(Add(Abs(flat), Mul(lever, Abs(Atan2)))...` with the opaques under a `Quotient` of dot products, which is the foot on the axis.
- A backtrace at `Sym::opaque`: 42 of 42 from `extent.rs` `anchor_step` via `surface_anchored_at`, called from `topo` `closed_form_of`.
- `anchor_step` returning `T::from_f64(x)`: the counts in point 4. The test still fails with the same receipt.
- Unpinned runs of the door's decline over the whole test (432 declines, all predicates) also show `Atan2` over boxes that really hold the origin and `Powi` of values near 1e180. Not attributed to a predicate; someone should look at the 1e180.

**What a probe lane should run next**: the same build (box arm off, place as a literal) with the print at `drive::classify_replay` naming each replay's first escalation. If the first refusals are `positive_volume_exact`, `props_meridian_on_surface`, `carrier_line_circle` (M22b's list), this row is closed by the place change and the test is held by other rows. If margins are still invalid elsewhere at an opaque node, trace its mint: another place is the same fix, a solved value is E12's frontier and a different question. Also: f64 member rebuilds of whatever certifies, and the suite with the literal, to learn what the "nothing re-values" comment protects.

**Claims I could not check.**
- Whether other `from_computed` place-steps (`scripts/gates/from-computed-sites.sh`, `FROM_COMPUTED_PLACE_STEPS`) reach decided margins the same way. The fix should be the constructor's, so each is covered without a per-site edit.
- Whether DL5.2's place row ("it does not leave that operation") is meant to forbid what `surface_anchored_at` does: the place does leave, inside the axis point the anchored surface holds. If the row is read strictly, the anchored surface is the violation and the alternative "take no place at the symbolic scalar" gains weight.
- The cone lane decides its junction gaps in space (`cone_loops`) while the cylinder and torus decide them in the chart metric. Two spellings of one question, off this row.

**Does this need Ev?** The constructor change adds no ratified sentence and applies E12 as written, so it does not wait. It goes to Ev only if the implementer finds the place must stay an unknown for a reason that conflicts with E12, or if DL5.2's place row is to be re-worded.

**Bearing on READREACH.** `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided`: lean yes, E12 should say it. `a-values-validity-and-a-selections-arm-...`: validity read through the door is only as good as the door's reach, and places are one thing that shortens it.
