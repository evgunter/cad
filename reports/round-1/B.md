# Designer B, round 1

## Position now

**The fold step inside `Path` (as in my report and C's), and C's `Outline` as a kind of its own.** The first half is held; the second is new to my answer.

## What moved me, and the fact

**A fact I had not found:** `VarKind::Path` has a second reader. `OperandSlot::Outline` (`crates/editor-core/src/operand.rs`, both slots typed `SlotKind::Is(VarKind::Path)`) feeds `ScrewStance::Around`, which reads the chain as "an open outline … in a plane that holds the axis", with the axis "the outline's own x or y axis, moved" (`node.rs`). That reader has no sentence for a folded chain. My report said a fold leaves no state that can be written wrong; with one kind that was false: a folded path in the outline slot would need a run-time refusal.

I take C's cure rather than A's for a reason that holds without any fold: **`Path` already means two things.** A curve to travel along and a boundary with material on one side are different values: a sweep's path may end anywhere, an outline must end one climb from its start along the axis, and an outline's two sides differ. LQ3(a) split `Path` from `Profile` for exactly this ("so no profile reader meets an open loop"). So `Outline` is right today, and the fold only makes the cost of not having it visible. A's design keeps the flat reader typed too, but by leaving `Path` with both meanings and adding a third kind beside it.

## The three questions

**1. Does "written points are read in one frame" survive a fold?** Yes, as the rule is written. PATHS-DESIGN §1: "every step is a closed form of the numbers it reads"; §2: "Every written point is in the profile's own coordinates. Only lengths and `turn` angles are relative." Under a fold every written point is still a point of one flat chart, and every step's closed form is what it was: the flat chain is computed exactly as today, with the fold ignored. The fold is then one rigid motion applied to the tail, which is what `heading` already is for the whole. So "no step changes what another step means" holds in the chain's own terms.

What A's objection rightly catches is weaker than a breach and I concede it: after a fold a written point is a coordinate in a development, not in a plane the author can see in the part. In A's form each stretch's points lie in the plane its legs really lie in, and an edit in one stretch moves the next rigidly instead of reshaping it. That is a real ergonomic point for A. It is the same data in other charts, so it does not decide meaning.

**2. Does a fold make a flat-only reader need a run-time check?** With one kind, yes: `ScrewStance::Around` is one. I found no other reader of a `Path` value: `SweepMotion::Path` and the outline slot are the only two (`node.rs`, `operand.rs`; `Point2`, `Direction2` and `Axis2` poses are of a profile). With `Outline` split off, no: the only reader of `Path` is the sweep, which has a sentence for every folded chain.

**3. A sharp corner at the change of plane.** The fold writes it, between any two legs: fold about the arriving direction, then `turn` in the folded plane. Any pair of directions is reached, since the plane of the two is some fold of the arriving plane, and at a tangent joint arriving and leaving directions coincide so the order cannot matter. A's form cannot without splitting a straight leg, and not at all between two arcs (A says so). A's remedy, "a stretch may later start with a corner", is the fold's joint data arriving by another door.

## Was my own argument answered?

- *One vocabulary (LQ3), every step unchanged:* A answers that the PATHS algebra is "untouched" only in A's form. Both forms leave every existing step untouched; the fold adds one step, A adds one kind and a list. Not refuted.
- *The path is one value:* A agrees this matters (it is why A rejects the list on the sweep) and meets it with a new kind. Answered, at the price below.
- *No writable wrong state:* refuted for my report as written, by the outline reader. Restored by `Outline`.

## What I still dispute

- **A's third kind gives a planar route two spellings** (a `Path`, or a space path of one stretch), and the sweep's slot admits two kinds. A mitred frame, a common part, has no natural spelling in it.
- **A's claim that a fold breaks PATHS' rules.** It does not, as quoted above; PATHS-DESIGN §7 ("paths that leave their plane" out of scope) is a scope note that this ruling would lift, not a principle.

## Where A could still be right

If Ev weighs "a written point is where it is in the part" above "one chain, one value, corners anywhere", A's form wins, and it is sound. It is the closest alternative, and the two lower to the same legs, so either can later be offered as a form of the other. Confidence in fold plus `Outline`: **likely**. Unchecked by me: whether validation of an open chain refuses a flat drawing that crosses itself (I found no such check); if it did, a folded route whose development crosses would be refused wrongly, and that would favour A.
