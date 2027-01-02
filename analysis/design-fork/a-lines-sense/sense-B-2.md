# Round 1, designer B

## What I recommend now

**A reading has a sense only where the part or the author gives it one. The direction a carrier is stored with is neither.** (sure)

1. **`Line` is a kind**, an axis with no sense. It is what an edge, a rim or a round wall gives when nothing more is written. Its direction cannot be read out of the value. Only seats that do not turn on the sense admit it, and that is checked by kind at the door. (likely)
2. **`Axis` and `Pivot` read off a cell always carry a written sense, in one of three forms:**
   - **`along` a direction**: any `Direction` read of the same space. Refuses in the band around square.
   - **`from` an end of the cell**: a straight edge from one of its end vertices, or a round wall from one of its rims. Read off the topology, with no margin. *(The wall's half is new, from A.)*
   - **`opening`**: the way a cone opens, from apex to wall. Any other carrier refuses, typed, at evaluation. *(New, from A.)*
3. **A flag's line stays as it is**, the sensed reading of a straight edge beside a face.
4. **`angle`**:
   - two bare edges or lines: 0 to 90°;
   - two stated senses: 0 to 180°, so it has to admit `Line`, `Axis` and `Direction`;
   - two faces: outward normals.
5. **The public readback's private direction is the same rule and a later step.** It belongs to the frame row.

What moved: the cone, and `from` for a wall. What held: the `Line` kind, and `along` as the general form.

## 1. Is a line a kind of its own? Yes; my argument was not answered

**The quieting rule settles it.** `checks/quieting.rs` writes `distance(axis, axis) = 0` as a `PoseDef::Axis { of }` on each of two bare cells. A's report does not mention it. Under A's form the kernel has to fill in a sense there, and each way of doing it is bad:
- **It picks a rim or a face.** Then the kernel writes a picked direction into the document as if the author had stated it, which is the defect itself.
- **The choice then does harm.** If that rim is later filleted away, the assertion's read is unresolved, and the finding it quieted comes back. Nothing about the coaxiality changed.
- **It asks the author.** The question has no bearing on the answer.

The rule's decode (`read_directly_off`) would also have to ignore the sense, so the code would know that it means nothing.

Today's `distance` between two axes says the same more weakly. The function named `pose_distance` in `eval/measure.rs` uses the directions only in a parallel test, a point-to-line distance and `magnitude(..)`, and none of these turns on a sign.

**A's "B can be added later" is true, but the first reader already exists.**

**Is a kind that no mate folds a flaw? No. The text overreaches, in two places:**
- "A pose is a frame known up to its kind's symmetry, a subgroup of the rigid motions" holds of a line. Its group is the cylindrical one plus the half turns that swap the ends. Only the next phrase, "the same `Subgroup` the mates fold", fails. That phrase describes the other kinds and is not the principle.
- "There is a kind for each subgroup that is the symmetry of something a cell determines" asks for too much. Read strictly, it also demands an unsensed pivot, for a circular edge alone. Nothing would read one, so I would not build it. **It should say: for each such subgroup *that a slot reads*.** That admits `Line` and excludes the unsensed pivot.

A mate of two lines has two solutions, so no mate admits one. That is an ordinary refusal by kind, as a flip refuses a point.

**What A has right:** the seats are few, and the two designs give the same answer on every directed seat. If Ev would rather not have the kind, A's form is sound everywhere except in what the kernel writes for itself.

## 2. How a sense is stated

| Form | What only it can say | Verdict |
|---|---|---|
| `along` a direction | A rim's pivot (a rim has no ends); a torus; agreement with another part or a datum; an edge between two curved faces | Keep: the general form |
| `from` an end vertex | A corner's angle, and "0.3 m in from this corner", with no margin | Keep |
| `from` a rim, for a wall | A rod whose ends are both round, so no flat face gives a direction | **Add** |
| a rim with the flat face it bounds | Nothing: `along` that face's normal is the same direction, since the normal is parallel to the rim's axis | Second spelling; drop |
| an edge with one of its faces | Already exists, as the flag's line | Keep as the flag, not as a form here |
| a wall with an end *face* | Nothing beyond `along` that face's normal, or `from` its rim | Second spelling; drop |

**What moved me on `from` a rim:** A listed it, and the round-ended rod is an ordinary part that my two forms reach only through a datum. A datum says "the space's z", not "away from this end".

**It can be exact.** Which way the wall's boundary runs round the axis, seen from the outward normal, is fixed by which half-edge bounds the wall and by stored signs taken together. That is how `flag_in_body` works. A rim with the wall on both sides refuses, like `BothSides`. I have not checked a boundary made of several arcs, or one that does not go round the axis. Those should refuse unless the sign is as plain there. (likely)

**The vertex and rim cases are one form**, "from this end of it". So the family is: along something, from an end, or its own opening.

**The viewer may still offer a rim's flat face by one click.** It then writes `along` that face's normal.

## 3. The cone: A is right, and I change my answer

**The sense is a fact of the face.** Take the apex out of a double cone and it falls into two halves. A face's interior is connected, and it cannot contain the apex, because no neighbourhood of the apex on a double cone is a disc. So every cone face lies on one half. (sure, by topology)

**But the stored axis is not that sense, so reading the cone alone as today would still be wrong:**
- `topo::offset_nappe` says that which half a face is on "is a fact only the face has". It decides `Opening` or `Mirror` from the face's corners, about the stored axis.
- Cone faces on the mirror half do occur: the offset code turns distances for them, and `step-import`'s `build.rs` handles them. `recognize.rs` orients its own cones to the opening half, so this differs between mints.
- I found nothing in `sweep` that normalises it. I did not run a revolve to see one. (likely)
- So the reader takes the stored axis and turns it by `face_nappe`. That is a decision with a margin, and it refuses a face whose corners are all within the band of its apex, or whose answer is in the band.

**Why a written form, and not "a cone is read alone":** the door knows only that it has a face, not that it lies on a cone. If a bare read were good on a cone and not on a cylinder, the refusal would move from the door to evaluation, and we both want it by kind at the door. Writing `opening` keeps that. It also fails loudly if an upstream edit turns the cone into a cylinder.

**My first report said a cone's axis is no safe default.** That holds of the *stored* axis, and I wrongly carried it over to the cone.

**It also gives a start to** `work/ux/a-cones-pivot-opens-by-its-axis-and-may-land-head-down.md`. Two cones read `opening` and mated `same` seat a countersunk bolt. The viewer can offer that pair.

A rim between a cone and a cylinder can be read `along` the cone's axis taken `opening`.

## 4. Making the stored sign unreadable

**Part of the answer, in two places, and only the first belongs to this change:**
- **The pose value: now.** `PoseValue::Line` holds its direction privately, and gives its foot, distances, a parallel test, the angle between two lines, and "sensed by" constructors. This is what makes `Line` more than a label: a new reader of a pose cannot repeat the defect.
- **`topo::readback`: later, with `face-frame-and-edge-frame-…`.** I agree with A on where it ends.
  - Some callers ask about the chart itself and are right to (`geompred.rs`, `boolean/material.rs`, `revolve/mod.rs` and others call `face_pose` or `edge_pose`). Each has to be sorted into "asks about the chart" or "asks about the part".
  - The same type also hands out an origin and a `u_ref`. That row asks what to do with those, and the type should change once.
  - It is no new question for Ev if the rule above is approved.

**What must not wait** is `fn angle`, which reads `Carrier::Line.dir` and `Carrier::Plane.normal` directly and would stay wrong.

## Ratified text, as it now stands

> **A reading has a sense only where the part or the author gives it one**, never from the way its carrier is stored. A face's plane has its outward normal, and a cone opens one way. An edge, a rim or a round wall has neither end first, so it gives a `Line`. A slot whose answer turns on the sense reads an `Axis`, a `Pivot` or a `Direction`, and one read off such a cell says which way. Today's means are three: along a direction, from one of the cell's ends, or the way a cone opens.

And in the kinds sentence: "… and only for those **that a slot reads**", with "the same `Subgroup` the mates fold" said of every kind but `Line`.

## Still unsure

- The exact rule for `from` a rim on a partial wall.
- Whether `along` needs a lever larger than the unit one that `crossing` uses.
- Nothing was run in this round either.
