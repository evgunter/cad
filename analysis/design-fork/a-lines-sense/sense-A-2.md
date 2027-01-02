# Round 1 on a line's sense (designer A)

## What I recommend now, as the whole final state

1. **A cell alone gives a `Line`, a pose kind with no sense.** A straight edge, a rim or a round wall reads as a `Line`. Its value holds no readable sign.
2. **An `Axis` or a `Pivot` read off a cell states its sense**, in one of two written forms:
   - `along` a direction: any `Direction` read of the same space. It refuses typed within the band around square.
   - `from` an end vertex of a straight edge: the axis runs away from it, with no margin.
3. **A seat whose result turns on the sense admits `Axis` or `Direction`, never `Line`**, refused by kind at the edit and load doors. Sense-free seats admit either: `distance`, a cut by an axis, distance selection, and the pose slid, spun or carried. No mate equates two `Line`s.
4. **`angle`** reads 0° to 90° where either reference is a bare edge or a `Line`, and 0° to 180° between two stated senses or two faces' outward normals. It admits `Line`, `Axis` and `Direction`.
5. **A cone has a sense as a fact of its face, but the kernel cannot read it today.** So a cone reads as a `Line` like the others for now, marked *Not yet* beside the rule.
6. **The unreadable sign is part of the answer at `PoseValue::Line`**, and a build step at `topo::readback`.

This is B's form, plus my cone principle as a marked gap. I moved on points 1 and 2, half-moved on 3, and hold 4.

## 1. Is a line without a sense its own kind? Yes. I change my answer.

**The fact that moved me:** the kernel writes a bare axis into the document with no author to ask.
- `QuietingRef::operand` (`checks/quieting.rs`) builds `PoseDef::Axis { of }` from a cell, for the minted assertion `distance(axis, axis) = 0`.
- `MeasureVerb::admits` lets `distance` read `K::Axis` today.
- The cell itself cannot stand in: `distance(wall, wall)` is the distance between the surfaces, not between their axes.

Under my form the mint would have to invent a sense-giver and write it into a document. That is the kernel picking a direction and presenting it as stated, which is the defect itself. My form has nothing coherent to write there.

**Was my argument answered?**
- "Few seats want it" was wrong in the way that matters. I counted seats and missed that one of them is written by the kernel.
- "Its symmetry is no `Subgroup`" is not a flaw in B's form. The principle the sentence serves is that a pose is known up to the symmetry of what determines it. "The same `Subgroup` the mates fold" names today's means and says more than the principle needs.
- A `Line` that no mate equates is correct, not a gap: two lines made coaxial leave two placements, and a mate must leave one. The sentence should say that a `Line`'s symmetry adds the end-for-end half turn and that no mate folds it.

## 2. How a sense is stated: B's two forms. I drop three of mine.

- **A rim with its flat face** is a second spelling of `along` that face's outward normal. It belongs in the viewer as the proposal, and the document stores `along`.
- **A straight edge with one of its faces** is today's `Flag { face, edge }` read through `Line`. It exists, stays, and is not a new form.
- **A wall with one of its rims or end faces** is `along` the end's normal where the end is flat. Where it is not, it needs a rule for which way "away" is on a curved end; I had not written one. Any other direction or a datum serves. No need shown.
- **`from` a vertex** is the one cell form that earns its place:
  - it needs no margin;
  - it works where no face is square to the edge, as on an edge between two curved faces;
  - it states a corner angle directly.
  
  `along` cannot replace it without the author hunting for a far face.

**What moved me:** B's point that a sense resting on a neighbour the document does not name can be changed by an unrelated edit. My rim and wall forms did name the cell, so that was not the objection to them. The objection is that they are second spellings. `[recipe.forms]` wants one value written in a family of forms, not two forms for one statement.

## 3. A cone: the principle holds, the current means does not.

**Checked in the code:**
- `Surface::Cone`'s stored axis is the way its `v > 0` half opens (`crates/geom/src/surfaces.rs`, as quoted in `work/ux/a-cones-pivot-opens-by-its-axis-and-may-land-head-down.md`).
- A face may lie on the `v < 0` half. `chart_point.rs` handles the "mirror nappe" throughout.
- `readback::face_pose` gives apex, axis and the face's sense, but not which half the face is on (that row's reading; I did not re-derive it).

So the stored axis is **not** a fact of the face. My first report's "cone alone stays a pivot" would have read a picked direction on every face of the mirror half. B is right about today's code.

**What I hold:** the sense apex-to-wall is a fact of the solid. No reflection of a cone face onto itself reverses its axis, so the argument that forbids a sense for an edge does not apply. The ux row asks for exactly this direction. Denying it in the rule would make the rule say less than is true.

**Not checked:** whether one face can span both halves through the apex. I found nothing that forbids it. If it can, that face refuses, as a flag's `BothSides` does.

**Result:** the rule says "a sense that the solid fixes". A face's outward normal and a flag's side are today's instances. The cone is a *Not yet* with its own row: the readback must first say which half a face is on. Until then it reads as a `Line`. This is sequencing, not a question for Ev.

## 4. Turning the stored sign unreadable: part of the answer at the value, a build step below it.

- **At `PoseValue::Line`: part of the answer.** If a `Line`'s direction can be read with its sign, the kind is a label and the next reader repeats the defect. The value offers foot, distance, parallel test and acute angle, and the two sense constructors.
- **At `topo::readback`** (`edge_pose`, `face_pose`): the same rule one layer down, and the means by which `edge_frame` and `face_frame` stop handing the sign out. It decides nothing that Ev needs to rule on, so it can land with this or after.
  - Its neighbour row, `face-frame-and-edge-frame-…`, still has to say what those two functions return.
  - `flag_in_body` is the one reader that must keep a sign. It folds it through which half bounds the face, so it needs a constructor of that shape.

Nobody argued against this. B's report does not address it. I hold it, in these two tiers.

## Confidence and what is left

- **The whole final state above: likely.** The rule itself: sure.
- **`Line` as a kind: likely**, on the quieting fact.
- **Cone as a marked gap, not a settled "like the others": likely.** It is the only place the two reports still differ in wording. It changes no behaviour today.
- **B's off-question finding** about the lint's offered axis mate (`coincide/edit.rs`) applies under this state too. That mint must name `Line`s or state senses. I did not read that file.
- **Nothing was run.**