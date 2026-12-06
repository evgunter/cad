## For Ev

**Recommendation (likely): no new decision. One sentence you approved gets a clarifying clause, and three of the census's rows collapse into one change.**
- **The change:** at the box scalar, *reading a value's bracket is itself the read door*. A bracket is the pair (`Sym<Interval>`) giving up its enclosure: an endpoint, a validity test, or a hand-off to plain `Interval`. That bracket becomes the meet of the computed interval and the expression's enclosure.
- **What it covers:** every hand-off to a certified lane, every reported range, and every bracket or validity read outside the decision door, by construction and not site by site.
- **The clause:** the kept role "a box in a chart's own coordinates" is true only where the geometry bounded over the box is fixed.

**Terms.**
- *Pair*: `Sym<Interval>`, a value's computed interval with its expression (the value as a function of the parameters).
- *Lift*: handing a box value to code that computes at plain `Interval` (`Interval::from_certified`, `lift::Certified*`). After a lift there is no expression.
- *Chart cell*: a box in a surface's own (u, v) coordinates.
- *Tier-3 lanes*: the certified checks (volume quadrature, clearance/injectivity, cell-in-face, section bounds, SSI enclose/certify, spline faces).

**1. The premise, lane by lane** (likely; from the census and the module docs, not traced to a leaf).
- **At a point (zero width) the decision's sentence is true of every lane.** A lift then loses only rounding, and the lanes use `Interval` for two kept roles: the enclosure of one value, and subdivision of their own chart cells.
- **Over a box of real width it is true of the cells and false of what lies over them.** A cell's (u, v) are independent coordinates, which is the kept role. But the carrier's coefficients, radii and frames lifted into the lane are functions of the parameters, so the lane really works over the product (cell × parameter box), and the lift drops the parameter half's dependence:
  - **clearance, injective, cell_region, SSI enclose/certify, carrier_net, spline_face:** both. Cell subdivision is kept; the lifted geometry is a read.
  - **section_bounds:** a box read outright (its own doc says "a statement holds for every member of the box").
  - **the quadrature lane:** box reads, plus *reported* ranges (its volume re-entered as a midpoint and a pad).
  - **`eval/wire.rs`' clearance bounds:** reported.
  So the round-6 lists (mine included) put these lanes under "keeps" too broadly.

**2. The final state, and the text.**
- **(i) Recommended: a lift of a box value is a read.**
  - At the pair, `Bounds` (`lo`/`hi`/`certified_bracket`, and so `from_certified` and the sealed lifts) returns the meet of the interval and the expression's enclosure over the box. It is computed lazily and cached per expression node.
  - Each lifted coefficient is then as narrow as the expression allows. The lanes keep their concrete `Interval` arithmetic and their cell subdivision unchanged.
  - Text: the sentence "every read encloses it" already covers a lift once a lift is understood as a read. I would add to the kept role: "… a box in a chart's own coordinates, over geometry the box does not move; geometry that moves with the parameters enters such a box through a read of its expression".
- **(ii) Deeper, held behind a measurement: the lanes run at the pair, with the cell's (u, v) as further bracketed symbols.**
  - This also keeps the dependence *between* two lifted coefficients and between a coefficient and the cell coordinates, which (i) loses.
  - The first-order enclosure treats cell coordinates as just more variables: this is the classical "Taylor model over a subdivision cell".
  - Cost: every tier-3 lane becomes generic over the pair.
- **(iii) Rejected: re-spelling each lane's reads site by site.** That is ~160 reads in `injective` alone, the per-site discipline your decision retired.
- **What M29 changes:**
  - No driven leaf affected by a lift: (i) still lands, because it is also what makes reported ranges right; (ii) is not built.
  - Leaves affected and recovered under (i): done.
  - Leaves affected and not recovered (the members agree, yet the lane still reads wide after the lift): (ii) becomes a design row for those lanes alone.

**3. Bracket and validity reads outside the decision door: one state, not site work** (likely).
- The census's rows 3 (reported range), 4 (lifts, at depth (i)), 5 (bracket reads) and 6 (validity) are one thing. Each is a read that takes the pair's bracket instead of the door. With the bracket *being* the door, such a read cannot be written.
- What remains site work:
  - the arms (row 7: a selection's *value* is the hull of its arms). Reading it encloses the expression, which keeps the select. Wider values inside the build stay cost, by the shrink test;
  - an `f64` read off a bracket and re-entered as a fresh unknown (`from_computed`, `chosen_point` and kin, row 8);
  - off-log checks, already PR 7700's.

**4. The gates (section D): yes, a flaw, and it is evidence of where the door was put.**
- The door was specified as a protocol at decision sites, so the line could only be held by spelling-keyed gates. No gate can know that a value is over a box.
- Under (i) the type holds the line:
  - plain `Interval` cannot represent a widened parameter;
  - the pair's bracket *is* the door;
  - a lift can only take a bracket.
- A gate then needs to watch only the doors that leave the pair without `Bounds`: the `from_computed`/`chosen_point` re-entries, which already have `from-computed-sites.sh`.

**Confidence.** (i) as the final state: likely. The clause as clarification, not a new decision: likely, but it is your sentence, so it is shown to you. Rows 3–6 as one change: likely. (ii) wanted: unsure until M29.

## For the orchestrator

- **Cost of (i):** an enclosure of the expression per distinct node whose bracket is read, cached. M22's first-order reading is 0.9 ms an ask.
  - Unmeasured: how many brackets a tier-3 leaf reads. If it is ~10⁵, cache hits are what decide whether (i) is affordable.
  - Ask M29 to count distinct bracketed nodes per leaf.
- **(i) moves no member-containment promise beyond 2(a):** a bracket through the door encloses the real value, not each member's `f64`. That changes nothing for the lanes, which certify the real.
- **`Sym<T>::axis` building through `T::axis`** (census A) must change before `Interval::axis` refuses width. That is unchanged from round 5.
- **Rows:** fold 3, 4, 5 and 6 into one unit, "the pair's bracket is the read door", with the lanes' acceptance tied to M29; keep 7, 8, 9 and 10 separate. Row 11 (text) gets the clause above added to PR 7852's diff, shown to Ev.
- **Not checked:** whether any `Bounds` caller *relies* on the bracket containing the `f64` member result, rather than the real value. Look first at K-telemetry and the bounds_census dispositions, which argue at a `Dual`.
