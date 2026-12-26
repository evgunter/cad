# designer-1, round 1: edge class, points (1) and (2)

## What I checked in the code

- **Which edges at rest have no kept class: the other report is right, and I was wrong.**
  - `topo::rest_facts::EdgeClass::of` returns `None` for `Lamina`, `Mixed` and `InBand`.
  - `validate::wedge_reading` raises a finding for each of those except one: an `InBand` at `WedgeRung::Span`, an edge beside a spline face whose reading is not carried between stations. That edge is left unmarked and the body passes.
  - So my line "an undecided (`InBand`) reading is legal on a finished body" was too wide. The only undecided edge at rest is the Span-rung one.
- **The kept class exists and is public**: `Tier3Facts::class(edge) -> Option<EdgeClass>`, reached through `Geometric::facts()`. It keeps three shapes: `Crease(Convexity)`, `Seam`, `End(WedgeEnd)`. Cusp and slit are kept apart from creases.
- **Check 4 and the public door are one composition.** Check 4 calls `edge_wedge_at`, which is `verdict_of` read as a choice, the same as `topo::edge_wedge`. So the two routes cannot give different answers at one band; the difference between them is in what the types admit.
- **What the blend does at a cusp and a slit: it does not treat them as plain convex and concave.**
  - `battery::resolve_link` takes a cusp's *side* as convex and a slit's as concave, but tags the link `Branch::Knife`.
  - `arms.rs` picks a different root for that branch.
  - `battery.rs` refuses `BlendError::KnifeEdge` on it where the arm is unbuilt.
  - The chamfer refuses every `End` outright (`ChamferArmUnsupported`).
  - So "the blend already reads them so" holds for which side the ball rests on, and not for the class.
- **Which bodies a selection reaches.** `candidate_matches` takes a `Framed<T>`, whose body is `Held::Finished` or `Held::Leaf`. A leaf has no tier-3 facts. `Held` has a door to the finished body, and a leaf that cannot be finished already reads as `NodeErrorKind::UnfinishedLeaf`. I did not trace whether `select_where` can call it on every path.
- **The blend itself does not read the kept class**: it calls `topo::edge_wedge` on a `&Body`. No non-test reader of `Tier3Facts::class` exists outside `rest_facts.rs`.

## (2) Kept class or `topo::edge_wedge`: I moved to the kept class

- **What moved me:** the fact above. With the kept class, the body-level query takes a finished body, and lamina, mixed and in-band are excluded by the type, not by refusal arms that can never fire. "Undecided" then has one meaning: check 4 kept no class.
- **Was my argument answered?** Yes. My reason for `edge_wedge` was "one reading, so selector and fillet cannot disagree". The kept class is that same reading, already made.
- **One thing I add:** the leaf case should not fall back to `edge_wedge`, as the other report allows. That would bring back the second path and its three impossible outcomes. A selection asks the finished body; a leaf is finished first, or refuses as it already does.
- **Off the question:** the blend battery is then the reader that decides a decided fact again. It belongs on a row, not in this unit.

## (1) Three classes or five: I hold five, less firmly

- **The other report's best argument:** with five, an author who asks for "convex" silently misses a cusp; with three, a cusp is included and a verb that cannot handle it refuses loudly. That is a real point, and it lowered my confidence.
- **Why it did not move me:**
  - The blend, the chamfer and the kept class all keep cusp and slit apart, so "nothing changes for the author at that boundary" is not true of the verbs the selection feeds.
  - DESIGN `[topology.conventions]` itself groups differently: "a convex crease, a concave crease or a tangency". By that wording a cusp is a tangency, not a convex crease. Three classes must pick one of the two groupings; five with a set can say both.
  - The point about a crease closing toward angle 0 at its ends does not bear on it: that edge is still a crease (C7). A cusp is tangent along the whole edge, and the kernel decides that with a margin.
- **Was my argument answered?** Partly. "No caller wants the split" is true, and no caller has a cusp in a selection either. Not answered: under three, "convex" names an edge whose faces are tangent, and "the creases" cannot be said.
- **It is not Ev's question.** Either is easy to change, since a selection stores names and not its query. I would keep "cusp counted convex" out of the sentence put to Ev.

## Current recommendation in full

**(1) Five classes, as a set** (lean; was likely). By material angle θ at the edge: cusp (0), convex (0 to π), smooth (π), concave (π to 2π), slit (2π). They are exactly the kept `EdgeClass` values, so the atom maps nothing. "The creases" is {convex, concave}; "less than a half turn of material" is {cusp, convex}. If the orchestrator takes three, the mapping from cusp and slit must be one `topo` function that the blend's side choice also calls, as the other report says.

**(2) The atom reads the class the body was accepted with** (likely; sure on the facts).
- `topo` owns it: a query over a finished body returning the class or "not read". `editor-core` owns the atom, its set and the refusal.
- **Undecided** means only that check 4 kept no class: today the Span-rung edge beside a spline face. The selection refuses naming the edge, unless the set is all or none, or an earlier atom already settled the candidate. The refusal goes when `an-unread-edge-is-left-unmarked-not-refused-at-rest` lands.
- A leaf is finished before it is asked, or refuses as an unfinished leaf does today. No fallback to `topo::edge_wedge`.
- No new margin or `sel_*` site. SELECT-DESIGN §1 gains the sentence that an atom asking what the kernel already decided reads that decision.

**Not checked:** that `select_where` can reach `Held`'s finished door on every path, and how often Span-rung edges occur on real bodies.
