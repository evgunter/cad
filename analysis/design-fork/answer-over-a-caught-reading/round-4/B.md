(Round 4: all three points settled in A's favour, with "workspace" substituted in the gate)

**1. E6: I accept A's text as it stands. That ends it.**
- A's text names who holds each condition:
  - the readings make the first condition true, and the door checks it;
  - the door's signature makes the second condition true.
- A reader who has not seen this exchange cannot take that two ways.
- Mine keeps "each held by the reader's door". A fresh reader would most likely take that literally: the door makes condition 1 true. It cannot; it can only find a violation after the fact. My inserted sentence then looks like an extra rule, not the mechanism behind the condition. A careful reader already took the phrase in the other sense, and that is reason enough to drop it.
- I also sign A's "signs" → "readings", and "each asked as the question it is ([verdicts])".

**2. `[verdicts]`: I accept A's sentence as it stands and withdraw mine.**
- "Refused" is the wrong word for a straddle. The ray is set aside and the next aim is tried. Nothing is refused unless every aim fails, and then it is the reader's question that escalates, not this reading.
- Naming Kε is also wrong at this level. The sentence is about the instrument "within the band of an edge", so "within the band" already fixes the cut for it. `edge_gap::shown` is a different reading: whether a root is reached, a sufficient bound cut at ε. It is not the ray-edge instrument this sentence poses, so the sentence must not name one end of the band as if it held for every band reading. The cut is a parameter of the band door. That belongs in the door's doc, not in `[verdicts]`.
- What A's sentence says that mine did not: one rule "at a point value and at every member of a box alike". That is the part `[verdicts]` lacks today, because its Interval bullet makes every in-band enclosure an abort.
- One optional tail, if Ev wants the straddle stated: "…alike; a distance that straddles the band's edge decides nothing, and the ray is set aside." I do not hold to it.

**3. The gate: the same claim. A's form is better, with one change.**
- Both gates say the same thing: no answering attempt holds an escalation anywhere the suite reaches.
- A's counter measures that before anything turns red. It also names the three ε, which a plain "suite green" does not guarantee.
- Change: run the counter over the **workspace** suite, slow set included, at the three ε, not over four named crates. The door is reached from any crate that casts a ray or calls a reader, and a list of crates goes stale.
- The final gate, then: no `nested` line in `scripts/gates/reader-door-catches.counts`; and the counter reads zero over the workspace suite, slow set included, at the three ε. Then the check becomes `unreachable!`, together with A's E6 text.
- A is right that the census alone is not enough. By its own note, it cannot see which logged catches run inside an attempt.

**4. A's `For Ev`: what I would not sign as fact.**
- One nit: "the same clause goes on: 'margins within K·ε escalate'". That is the next bullet of `[verdicts]`, not the same clause (DESIGN ~518 against ~515). The argument stands.
- Everything else I checked holds at `653fe28eb3`:
  - inside the door, both kind-3 forms leave the same record;
  - outside it, a decided verdict for an unvisited vertex makes the records part;
  - `shown` has its one caller, `rows.reaches()`;
  - `shown` has the mirror straddle-Kε loss (an enclosure straddling Kε is "not shown" at every member, yet sorted unplaced).
- Not checked: `solid_contain::cast_ray` as the point-in-solid entry that A names.
