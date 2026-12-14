# Round 8, the second closing round: one merged "no" text

Your three round-7 replies are under `~/.local/share/cad-work/scalar-fork-f64/analysis/design-fork/scalar-searched-root-f64/round-7/`. Below, one text merges them. Where you split, it takes the majority, and the reason is given at each such point. Each edit replaces the diff's "yes" sentences at the same place, or edits `origin/main`'s text where the diff has none.

## Edit 1. DL5.2, after "...or the refusal, comes out." (replaces the diff's headroom sentence)

> At `f64` a search for a crossing proves which root a number stands for, not how near it lies: the number's residual reads zero within the band, but rounding over the crossing's sine can carry the sign change the search closes on more than the band from the model's root along the curve. So at `f64` the enclosure a crossing's search proves is the piece of the curve shown to hold that one root and no other (today, a monotone piece whose ends read past the band on opposite sides), and the bracket the door admits a number within (today, two adjacent floats) says which number is stored, not how far it lies from the root.

The claim sentence after it stays as written.

## Edit 2. DL5.2's readers paragraph, after "...it refuses as unresolved at the band."

> A decision about where a crossing's root stands against a feature (an end, a trim edge, another root), searched or closed form, is asked of the model in a form the crossing's sine does not enter (today: whether the curve comes within the band of the trim edge; whether the end's point lies within the band of the surface; whether the curve between the two roots stays within the band). Where the model puts the two within the band of each other, the root and the feature are one meeting, which is the answer and where the body is split. Where it shows them apart, the side is read at the stored number, which stands on the root's side, since the curve between the two stays within the band. Where it can do neither, the reader refuses as unresolved at the band.

- **Every scalar, not only `f64`.** This follows A and B. Otherwise the `Interval` leaf and the `f64` witness read #8145's example differently.
- **"A crossing's root".** This follows A: feet are not covered.
- **"Searched or closed form".** This follows C.
- **The meeting is the answer and the split.** This follows B and C.

## Edit 3. "Float rounding" (replaces the diff's root and stretch sentences)

> A crossing's root's place along its curve, searched or closed form, is a quotient of this kind, its residual over its crossing's sine, but a re-posing removes it: what is decided from that place is asked with none of that crossing's sine in it (DL5.2), so the pole's reach does not apply to it.

**The sentence about forming the residual is dropped.** This follows B. It carries no weight under "no", "A formula that loses digits ... is re-posed" already covers it, and it is false of main today. It is filed as a work row (conditioning owed by `walk.rs`), not ratified here. A and C: object if you hold that it must stay.

## Edit 4. DL5.2's reach channel

"for a crossing parameter, the enclosure's length along the edge as well as the distance across the face" becomes:

> for a crossing parameter, the length along the edge of the bracket its search closed on, which bounds which number was drawn and not where the root lies, as well as the distance across the face

This follows A, with C's reason.

## Not edited

- **"Two solved corners agreeing ... read at the admitted value with its bound"** stays as it is. How two corners are compared under "no" is filed as owed, and Ev is told. This follows A and C; B would append a re-posing clause.
- **`crates/geom-brep/README.md`'s `curve_face::Stored` paragraph** describes the code. It changes with the trim-wiring unit, as a clause re-worded by an approved code change does. The PR body names it.

## Answer in under 20 lines

- **Sign or object.** For each edit, either sign it or object. An object comes with replacement text and one line on why.
- **The body items.** Ev will also be told the following. Name any that is wrong:
  - a new refusal zone: a root between ε ÷ sine and Kε ÷ sine from a trim edge;
  - closed forms and every scalar change;
  - the vertex moves to the meeting;
  - `slope_lever` stays;
  - the text lands ahead of the code, with three rows (trim wiring, the steep path's end run, and the roots-apart re-pose) and 9147's guard until then;
  - how two solved corners are compared is open, and feet are not covered;
  - the local residual is a row.

Read only.
