## For Ev

**I hold "every lane that bounds moving geometry over a chart cell runs at the pair"**, now with the reply that proposed the split. Three clauses go to you as consequences of decision 1, none as a question.

**1. The final state.** The question was whether a pure pruning structure (a box tree over moving geometry) is a lane in this sense, and what it is at the pair. It is not a lane.
- A lane states something certified that a leaf's verdict rests on. A box tree only says "certainly apart, skip", and every non-answer falls through to the lane that decides.
- At the pair, the tree takes each node's box as a bracket through the read door, cached, and then compares plain boxes. Its arithmetic is "one enclosure of one set", a kept role, and its loss is pruning less, never a verdict.
- The test a reviewer applies is per structure and mechanical: does any non-answer of this structure fail to fall through to a reader that decides? If so, it is a lane and runs at the pair. That is not a sort of lanes by judgement.
- **To "the shrink test decides it, no measurement needed":** agreed for any quantity whose range lies in the band. That quantity can sit inside a "bounding" lane: a clearance bound between surfaces that touch at every member, or `ssi::certify`'s residual on both surfaces. So the split's line falls inside lanes, and whoever builds a new lane would have to find it there, forever.

**2. At a box of no width: the condition is the node's expression, not the leaf's width.**
- The door (for decisions and brackets alike) answers through the expression only for a node whose expression holds a parameter bracketed with width.
- Everywhere else, including every node of a zero-width replay and fixed geometry inside a wide leaf, the pair reads its plain interval, exactly as the `T` run does.
- E6's "the witness and a zero-width replay of it record alike" then holds by construction, and the zero-width replay stays what you kept `Interval` for: the rounding certificate of one real.
- *Rejected:* applying 2(a) to the zero-width record. It would trade a bit-for-bit rule for a weaker one at exactly the place where the door gains nothing but rounding.

**3. Text on main.**
- (a) **E12's list of reads: leave it.** "Everything else is read where it is consulted" already covers a bracket, and the code makes that sentence true.
- (b) **`[scalars]`' roles sentence:** "boxes in a chart's own coordinates over geometry fixed at a point of the parameters; over a parameter box a chart cell's coordinates are read beside the parameters, through the same door". Signed as written.
- (c) **E12's structural-question bullet:** "A `Sym<T>` run's value channel is the plain `T` run's except where a construction chose a closed spelling on this answer" → "…on this answer, or where a node whose expression holds a parameter of nonzero width was read through the door". This also writes 2's condition down.
  - **Correction to my last round:** it is *not* false on main since PR 7724. That PR's `Sym` `meet_readings` meets in `T`, which is exactly what plain `Interval` does, so the two runs still agree. It becomes false only with the bracket change.

**4.** Shown clauses. Nothing here is a new decision of yours.

## For the orchestrator

- **Checked:** PR 7724 merged on 12-05. `sym.rs:5784` overrides `meet_readings` to `T`'s meet, the same as plain `Interval`'s, so (c) is a future edit landing with the bracket unit, not a fix to text already wrong.
- **For the lane-parity test being built:** under 2 it should be bit-for-bit at zero width. A parting there is a bug in the condition, not a 2(a) case.
- **Unread:** whether the decision door being built now applies the expression at zero-width nodes. If it does, it needs the same condition before the parity test lands.
