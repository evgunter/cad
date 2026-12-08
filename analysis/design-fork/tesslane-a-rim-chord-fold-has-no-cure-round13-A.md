# Round 13 reply (fork 11: the rim-chord fold)

Nothing run. "Read" is the checkout or the lane's reports; "computed" is by hand; "assumed" is marked. Your list of what round 12 agreed is right.

**1. The reason for a cylinder or cone: I withdraw my geometric sentence. MOVED. The count may stand in the README, but not as "every … and none". AMEND to the other text.**

- **My sentence is not true of every face the test fires on.**
  - "Only just inside" is shown on one frustum and fails as wording at five pieces a turn. On a frustum of radii 0.9 and 1 with 72° chords, the fold read fires up to height 0.106 and the unrolled chords cross only below 0.097. At the top of that band the point stands inside the unrolled chord by 9% of the lens's depth (computed, from the closed form the lane's 0.0231 matched).
  - "The only triangle that chord can take" is shown on one face. It needs coaxial rims and no second point as close to the same chord. I cannot prove it for a hole or an oblique cut on a cone.
- **What is true of every such face** is the other text's sentence: the chord leaves the surface, and its triangle with the point is a fold even where the unrolled outline is sound. That restates the test and adds the measured band. It claims nothing more, which is its merit.
- **May the README give a count as a reason? Yes, in the idiom it already has.**
  - It states measurements as reasons for `MAX_FOLD_ROUNDS`, the cone's rows and `MAX_CORRECTION_ROUNDS` (read, `crates/mesh/README.md` lines 165 to 184).
  - Each is marked "Measured", bounded to what was read ("no natural face of the suites came near it"), says "held by no row" where none holds it, and says where the table is ("the table is in PR 7615's body").
- **"On every face … and on none" is more than the count can carry.** It read `mesh`'s ci set and eight added bodies. It read no slow row, no `sweep` row, 192 non-conic pairs, and no cylinder or cone face with a hole in a lens. The sentence has to say what was read.
- **What a wrong guess costs.** If a right face outside the suites fires, it gains a rim point. It does not refuse and it does not mesh wrong. That is why a measured reason is enough here.

**2. "Read in space": inside the parenthesis, at its head. STANDS.**
- It governs three readings: the fold read, the nearest point and the face's side. Those are what the lane measured, and the parenthesis is where they are stated.
- In the first sentence it would qualify "lens", which the reader has not yet been told how to read.

**3. The surfaces left out: the other's sentence, with one word changed. MOVED.**
- Mine ("a surface that does not unroll") speaks for the sphere and for NURBS faces. Neither was read: the pole map gave zero faces to the hook (read).
- The other's names the torus, which was counted. But the lane's example is a point across the donut's hole, not across a tube (read). "Far across the face" covers both.

**4. The first addition, whole.** It is the other designer's round 12 text with three changes: "read in space" moved into the parenthesis, the count bounded and marked as measured, and "across a tube" widened.

"On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face, between the chord and its arc. Where one does (read in space: the triangle of the chord and the point is wound against the face, by the one fold read; and the point of the chord's arc nearest it, its foot, is strictly inside the arc, with the point on the face's side of the arc there), the chord takes a point at such a foot, until none stands in a lens. On a plane such a point lies outside what the face's chords bound, though the face holds it: the chorded boundary crosses itself, or its loops no longer nest as the face's do, and no triangulation of that boundary is the face's. On a cylinder or cone the chord leaves the surface, and its triangle with such a point is wound against the face even where the unrolled boundary does not cross. The rule names these three surfaces on a measurement, held by no row: over `mesh`'s ci set and the bodies added to it, at eight and at five pieces a turn, the test finds a point on no plane, cylinder or cone face that meshes right, and on each one there whose chords make its mesh refuse or come out wrong; on a torus it finds points far across the face where nothing is wrong (the tables are in PR 8761's body). Every face is read against the same chords and the cuts of a round are applied together, so no order of edges is read."

Assumed: PR 8761 is the PR that will carry the tables. If the unit that builds rule 2 pins the right bodies in a test, "held by no row" becomes the name of that row.

## For Ev (changed parts only)

**Replaces "Why these", the rule 2 bullet:**
- **Rule 2:** on a plane, a boundary point in a chord's lens means the chords cross, or a hole lands on the wrong side of another loop. No mesh of that boundary is the face (proved). On a cylinder or cone the chord leaves the surface, and its triangle with that point is a fold even where the unrolled outline is sound (measured on a frustum that refuses today).
- **Why only these three surfaces is measured, not proved.** Over the `mesh` ci set and eight added bodies, the test finds a point on no such face that meshes right. On torus faces it finds 1,369 on right meshes.

**Replaces "Confidence", the last line ("Only just inside"):**
- That rule 2 never touches a right face outside what was counted: `likely`. If one is touched, it gains a rim point; it does not refuse or mesh wrong.

## For the orchestrator

- **Not counted, and worth one body each before rule 2 is built:** a cylinder and a cone face with a small hole in a chord's lens, and a cylinder cut by a steep oblique plane (a needle's bevel) with its rim points read against the bevel's chords. I tried the bevel by hand and found no false firing, on one example only.
- **A pin would retire "held by no row".** A test that the cut adds no point on the dovetails, the notched pipe, the plain cylinder and the plate with a hole makes the README's measured reason a held one.
- **The notched pipe's 78 nearest-point firings are the dovetail on a cylinder** (computed from the lane's sample: the chord is a notch's edge with the face above it, the point is on the rim across the notch). It is not a chord against the far rim within its span; that triangle is not a fold.
- **The sliver at five pieces a turn** (answer 1) is a reason to keep the lens read in space, not a new defect. The unrolled reading would miss more there than at eight.
