# Design report: a revolve's wall form is decided from values, and the door proves on it

## Recommendation (likely)

**A form chosen because a reading was Zero keeps, in its symbolic data, the amount that Zero set aside.** The wall stays a cylinder and no row is recorded. Its radius is stated as "the distance from the axis at some station of the leg", not "at the first end":

`radius = r_a + w·(r_b − r_a)`, where `w` is a *place* (a number the code chose, today 0).

- **At `f64`** this is `r_a`, so no body changes.
- **At `Sym`** a place is already its own unknown (geom-core README DL5.2, `Real::from_place`). The radius is therefore free of `w` exactly when the two ends are identically equal.

**Reason.** The defect is not a missing record. The carrier claims, at `Sym`, something its construction does not say. If the carrier is right, every reader is right (the carrier-pair verdict, margin identities, vertex fusions, tangencies, the census). None of them needs to know that a revolve classified anything.

**What the user is told.**
- *About a lone wall: nothing.* A cylinder that would become a cone is geometry following the values ([intent.geometry]), like a sketch line that would stop being vertical.
- *Where a coincidence rests on the wall being a cylinder:* that coincidence's own finding says so, at the radius, with the edit.

**Worked example** (`split_bore(true)`: the bore reads `bore` below and `bore2` above, the shaft reads `bore`).
- Today: `bore − bore ≡ 0`, "structural".
- Proposed: `w·(bore2 − bore)`, unproven at the radius. It vanishes exactly when `bore2` reads `bore`, which is the edit to offer.
- Ends swapped: `(1−w)·(bore2 − bore)`, the same answer.

## Premise check

1. **The wrong proof has a precise cause.** [coincidence.structural] calls a proof "a theorem for every value at which the construction takes the decisions it took here (E12)".
   - For a definite decision those values are an open set around the current ones. For a Zero they are only a thin slice, here `bore2 = bore` within ε. So the proof is formally true and says nothing about the family.
   - E12 needs that proviso for certifying a box, where those are the only values at which the body exists. The lint asks a different question, and D10 borrowed the proviso unchanged.
2. **The brief understates the plane case: the door gives incomplete advice today.** In corpus scene `revolves_on_one_axis`, each glued annulus has its height typed as two separate numbers.
   - The door offers `OneVariable`: one slot reads one other. That edit makes the row "prove" while each annulus's other end stays free.
   - With the plane carrying both ends, the offer goes away (prototype below).
3. **"Both ends" need not mean two radii on a cylinder.** One radius with a place in it is enough.

## Which of the two sentences applies

**It is a lane choice.** `LineRadial`, `LineAxial` and `ArcCenter` each choose the form of one face. No two cells are found to coincide, so "records nothing" is right. `work/lathe/revolve-wall-kind-escalates-in-band.md` already classifies the two line readings this way.

The sentences do not conflict once a third thing is said: recording nothing is only safe if the chosen form does not hide what it assumed. That is missing from the text.

One wrinkle: in a full revolve, `LineAxial` also decides whether the wall has a seam edge (a cone has one, an annulus does not). Read literally, "changes which cells the result has" would make it a structural act. The seam belongs to the chart, so I would say so in the text.

**Proposed text** (principle first; reword freely):
- **[verdicts.consumers]**, after "A lane choice records nothing": "and the form it takes keeps, in its symbolic data, what the Zero set aside, so nothing read off the form is proven that its construction does not say. An edge a chart needs only to close on itself belongs to the form." Today's means: a place on the span the Zero read as one.
- **[coincidence.structural]**, at the E12 proviso: "A decision taken as Zero holds only on the values that make it Zero, so a proof may not rest on one silently: either it is a recorded coincidence with its own row, or the carrier carries its margin."
- **[coincidence.door]**: keep the sentence; add "([verdicts.consumers] says what its form must carry)".
- **geom-core README DL5.2, "A place"**: today a place needs a result that is "the same set at every place". Add: "or the same within the band, where a Zero is what made the places one".

**Provenance.** The lane-choice / structural-act text came from PR 5113. Ev asked for "a general principle"; the wording is agent-written, and Ev approved it ("3 sounds good now! i'm not completely certain that we won't change this later"). The examples there were pcurve classes and section formulas. I found no sign that anyone considered a form whose data is later read at `Sym`. This therefore extends ratified text and needs Ev.

## The design, per form

The set-aside amount goes into the datum that is wrong for the family. What stays true for the family (the axis) is left alone.

| Zero read | Kept form | Carries |
|---|---|---|
| `LineRadial` | cylinder | radius `r_a + w(r_b − r_a)` |
| `LineAxial` | plane | origin at the leg's point at `w` |
| `ArcCenter` | sphere | radius `R + w·r_c` (`r_c`: the centre's distance off the axis); the centre stays on the axis, so coaxiality still proves |
| `ArcReach`, where the horn is kept | horn torus | major radius `r + w(r_c − r)` |

- **One door in `geom-core`** makes such a value ("`kept`, standing also for `other`"), listed in `from-computed-sites.sh`'s `FROM_PLACE_STEPS`. The radius witness (`geom::Radius`) needs a matching constructor that does not decide again.
- **It returns plain `kept` where the difference is provably zero** (`Expression::proves_zero`, whose licence is choosing between two spellings of one value). Otherwise every revolved wall would carry a place, and the re-valuation instrument, which makes no claim through a place, would lose coverage.
- **A run of collinear legs** should be classified from the run's two stored ends. Today `runs.rs` keeps its first segment's class.
- **The door's rim check goes** (`rim_radii` and its loop in `one_cylinder`). It is a second, partial statement of the same fact, and it sees only the rims a face still has.
- **The one-variable edit can return to revolved walls.** Offer it where reading one symbol for the other makes the whole residual zero. `difference_of_two_symbols` today requires a constant factor, so it must accept a factor containing places. Where several slots must change, today's component words remain correct.

## Evidence (prototype at 87e0a5610, now deleted)

I ran `coincidence_door`, debug build, with each form switched on separately.
- **Cylinder:** `split_bore(true)` flips to unproven at `Radius`. `one_radius` still proves its two wall rows and four `OnCarrier` rows, with all 14 rows unchanged. The only test that changes is the pin.
- **Cylinder with the rim check removed:** identical results.
- **Plane:** the only change is the misleading `OneVariable` offer becoming `OneConstruction`.
- **Sphere:** no change, so no scene there exercises it.
- **All three together:** `one_radius` unchanged.
- **Not run:** `split_bore(false)` with the change (the test stops at the first order; the algebra above covers it), the rest of the workspace, `revalue_corpus`, timing, the `proves_zero` shortcut, and the horn.

## Alternatives, as final states

- **B. Record each reading as a door row of the revolve.** Coherent: later proofs would be conditional on a row that is itself reported.
  - It lost because the row has no second cell.
  - It would report every ring drawn with typed coordinates (four findings for a plain ring) even where nothing meets the wall: noise about form, the reason PR 5113 rejected recording class gates.
  - The bore/shaft row would still say "structural", so reading it alone would mislead.
  - It also needs result-cell rows, which the document layer cannot name yet.
  - This is the one to pick if Ev wants to hear "this wall is a cylinder only at these numbers" on a lone part. It can be added later on top of the recommendation.
- **C. The door checks that a face's own boundary lies on its carrier at `Sym`** (the rim check, generalised). It lost because a later cut replaces the rims with circles computed from the wrong radius, and the check then passes.
- **D. The revolve returns its form margins and the door joins them to each proof.** Sound, but it is another hand-written side channel, which `the-coincidence-doors-construction-facts-have-no-one-source` wants gone, and only readers that know of it are right.
- **E. Use the mean radius `(r_a + r_b)/2`.** Fixes both orders of this scene, but falsely proves a wall `(a, b)` against a wall `(b, a)`.
- **F. One "revolved line" surface kind instead of cylinder, cone and plane.** Nothing is classified at construction, but every reader must then classify, against [one-way.readings].
- **G. Leave it.** Not coherent: a false "structural" silences the lint.

**What the recommendation leaves possible.** Two different revolves whose legs read the same two unequal-by-construction variables are reported unproven even where their cones would coincide. That errs loud, and one variable per wall clears it.

**Reversibility.** Easy: one constructor and four call sites, with no stored format and no `f64` value changed.

## Where else the class occurs

- **Section circles (likely, by reading only).** In `geom-brep/src/intersect.rs`, `pc_rim_alignment` (plane × cylinder) and `pn_axis_normal` (plane × cone) store a circle on Zero and drop the tilt. A later door row that reads that circle at `Sym` could prove too much. I built no failing scene.
- **Recorded, so sound:** the half-turn's coplanar caps (though the lint does not read that row yet, per its own item), the blend battery's Zeros, and boolean glue.
- **Not affected:** import, which has no variables.
- **A structural act with no record (likely; needs its own weighing).** A revolve vertex or segment read as *on the axis* changes which cells exist: move it and a pinhole opens or the revolve refuses. By [verdicts.consumers] it should be recorded, but that could report every solid shaft drawn from a typed 0.

## Confidence

- Lane choice, not a coincidence: **likely** (the seam wrinkle is the weak point).
- The carrier should carry the set-aside amount: **sure** that it closes the cylinder hole, **likely** as the best home.
- Sphere and horn formulas: **likely**, untested.
- Nothing said about a lone wall: **likely**; this is the part most open to Ev's preference.

## For the orchestrator

- **The question for Ev:** "When the kernel picks a special form because two numbers agree, should the form remember that it assumed so (and later findings say it), or should the pick itself be a finding?"
- **Row to correct:** `a-revolves-wall-classification-is-no-door-row` asks for one of two fixes "either way" the bore rows stop proving. Door rows alone would not stop them.
- **Two tests in this suite already fail without my change:** `two_copies_on_one_axis_glue_their_walls_on_one_axis` and `a_bushing_stacked_on_its_own_axis_glues_its_walls`. They appear to be the ones filed at `work/green/main-red-two-coaxial-coincidence-door-rows-read-four-vertex-fusions-as-asserted.md`; I matched them by title and did not open the row.
- **To file (I filed nothing):** the section-circle case, the on-axis case, and the incomplete `OneVariable` offer on `revolves_on_one_axis` if this fix is not imminent.
- **Unchecked:** at a dual scalar the cylinder carries only the first end's derivative, so a sensitivity to `bore2` may be wrong. It is the same root, but a place has zero tangent, so this design does not fix it.
- **State left behind:** worktree and build target removed, nothing committed. Small logs remain in `/root/.local/share/cad-work/coincide-dr-2` (`run2.log` and `t_*.log` hold the results above).

