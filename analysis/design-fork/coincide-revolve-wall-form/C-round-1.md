**Designer C, round 1** (no building, no commits; read `revolve-A.md` and `revolve-B.md` in full)

**1. Recommendation now.** The rule is unchanged: a proof may not rest on a Zero that is neither an identity nor a recorded coincidence. I move on the means, from "a record beside the cell" to A's form: the Zero travels in the symbolic value, and the door discharges every Zero reachable from the row's margin and from both cells' carriers.

Two things moved me:
- **A's argument about derived values.** A section circle or a fused vertex computed from the wall's radius is a new cell with its own description. My record sits on the wall and does not reach it, so a later row reading that circle would prove through the same hole. I had marked "the description the cell itself wears" as unsure; A's argument settles it against my form.
- **The checked slid-copy fact.** It shows the collection must read the cells' carriers and not only the margin. A's form does that, which answers my cancellation objection.

I keep one point from my form: the conjunction is made once, in `prove_row`, for whichever rung proves. It must not live inside one rung.

**2. The slid copy.** It should be unproven. The bushing's bore is typed by two literals, so two variables. Move one and the wall is a cone, and the copy slid along the axis is a cone with its apex displaced by the slide. The two are one carrier only while the ends agree, because a slide along the axis is a symmetry of the cylinder and not of the cone.

- Under my first form it comes out unproven: each cell's wall carries the premise `a2 − a1`, which is not an identity.
- Under A's form it comes out unproven only because the carriers are read; the margin alone cancels.
- B's place cannot get it right. The two cells are one surface record placed twice, so any datum in that record is the same on both sides and cancels. I think this rules B out as stated.

The pin `a_bushing_stacked_on_its_own_axis_glues_its_walls` (`CarrierVerdict` on the two wall rows) should therefore flip. It is a second false "structural".

**3. Strongest objection to my form.** Conceded, both halves.
- A's: it misses values derived from the wall, as above. Fixing it within my form means tracking dependency by hand through every operation, which is what the symbolic value already does.
- B's: it is a side channel that only knowing readers obey. This is true for any reader other than `prove_row`.

One residue applies to all three forms. A rung that reads no margin cannot see a premise carried in a value. If the first rung ever proves a pair by a kind's symmetry (a cylinder's slide), it rests on the same Zero. I did not check whether it does today; the bushing rows are pinned `CarrierVerdict`, so that rung leaves them. The text below is worded to cover it.

**4. Text for Ev.** The means is a builder's choice and the text should leave it open. What the text must rule out:
- a proof that passes because the Zero cancelled, or because the proof used a symmetry only the chosen form has;
- a per-kind fact written at the door (the rim check);
- a finding on a lone wall.

`[coincidence.structural]`, after "…takes the decisions it took here (E12).":

> A decision that read a definite sign holds at nearby values too; one that read Zero holds only where the values make it so. So a proof rests on a Zero only where that Zero is itself an identity in the symbols, or is a coincidence recorded at the door, whose own finding speaks for it. What a proof rests on includes every Zero on which a description it reads was given its form, whether or not that Zero's margin survives in the proof's own margin, and whichever rung proves. Today's means: a datum of a form taken on a Zero carries that Zero in its symbolic value, values computed from it inherit it, and the door discharges every Zero reachable from a row's margin and from its cells' carriers.

`[verdicts.consumers]`, replacing "A lane choice records nothing, never ends…":

> A lane choice makes no cells one, so it is no row and no finding; but the form it takes on a Zero does not forget that Zero, and nothing is proven through the form that its general statement would not prove ([coincidence.structural]). It never ends…

`[coincidence.door]`, replacing "infers no coincidence and records nothing":

> infers no coincidence and is no finding; what is proven through the form it chose rests on the Zero that chose it ([coincidence.structural]).

Three notes for the PR body:
- The door clause "a rung added there may only turn a finding quiet" is not broken. This corrects what counts as a proof; it adds no rung. The body should say that some rows turn loud: `split_bore(true)` and the bushing's two wall rows, both false today.
- ERROR-DESIGN E12 is unchanged. I agree with A and B that a parameter-box study wants the conditional theorem.
- B's seam sentence ("an edge a chart needs only to close on itself belongs to the form") is a separate, sound clarification. I would include it.

The fork for Ev stays as all three reports put it: whether a lone wall typed with two equal values is itself a finding. All three lean no, and it can be added later.

State: nothing built, nothing committed; my worktree was already removed after the first report. Nothing in this answer came from memory, and there is nothing new worth saving.
