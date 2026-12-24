# Fork 1, round 1: B's reply to A

**Where I land.** 1: I move halfway. My bare `a − b` reading was wrong; a levered reading replaces it, and I still differ from "by construction". 2: I hold, on a new argument about derivatives. 3: I hold, as a separate question that blocks nothing.
**One rule now covers 1 and 2:** *every wall is ruled along the vector as written, and is a `Cylinder` only where a round one is right to within ε over the whole wall, joints included; otherwise it is the elliptic cylinder, which is exact.*

I also take from A: the volume is base area × *rise*; read `cos θ` as rise over `|w|`, not from the stored lean; merge compares the right-section form, never principal directions; the flat-section refusal is an input refusal, not `WallInvariant`; a strut's selector follows the profile's own join.

## 1. What decides the kind

**Did A answer my argument?** In part. A gives the same reason for no refusal at 0.05° of lean, so we agree there. A does not address that a cylinder-or-cone choice in the revolve is already read from values (PR 9886).

**What I withdraw, and why (`sure` on the geometry).** I minted a `Cylinder` wherever `a − b` read Zero. That keeps every point within ε but breaks tangent joints. A line meeting an arc smoothly in the sketch stays exactly smooth under a shear, and the elliptic wall keeps it. A round stand-in turns the wall's normal by up to `(a − b)/a`. At r = 1 cm and `a − b` = ε that is 1e-7 rad, which over a 10 cm flat wall is 10ε of displacement. The sweep reads joints at the faces' extent, so a rounded plate leaned 0.02° could refuse `SliverJoin` for no geometric reason. A's instinct, keep the exact form, is right there.

**Why I do not take "known by construction" whole.**
- *A's rule measures too.* "Lean definite" against "lean reads Zero" is a banded reading of the top's sideways travel. Some reading is unavoidable, since a vector computed through a rotated frame carries rounding. The question is only which quantity to read, and "how far from round is this wall" is what the kind is about (`[intrinsic.meaning]`).
- *A's table has no row for a travel between ε and K·ε.* Today that escalates. If it still does, A keeps a refusal, over a range of a few nanometres. It should take the elliptic wall. (A may intend this.)
- *It leaves a hole on the ellipse.* An ellipse cut across a round bar and extruded along the bar has a round right section. That is a deliberate thing to draw, not only a measure-zero accident. A mints an elliptic cylinder with `a = b`, whose principal direction is undetermined, and says it "may need a typed refusal on that thin set". Reading roundness gives a `Cylinder`, which needs no principal direction, so the hole closes.

**Position now (`likely`).** One named reading per wall: `L·(a − b)/a`, with `L` the larger of `a` and the walls' extent, the lever the joints are already read at.
- **Zero:** `Cylinder` along `ŵ`, radius `(a + b)/2`, so the rims miss it by at most ε/2 (exactly `r` at no lean). **In band or definite:** elliptic. It never refuses.
- For a circle `(a − b)/a = 1 − cos θ`. The round range is leans below 0.008° for a 10 cm part, and rounding noise always falls in it.
- On an ellipse with `a − b` definite nothing changes from A's table.

**Across the two kinds.** A says a `Cylinder` and an elliptic cylinder that nearly coincide "refuse typed". Under `[verdicts]` a coincidence that reads Zero glues, so that pair needs a real coincidence row, refusing only in band. Both our rules need it, so it does not choose between us.

## 2. A lean that reads Zero

**Did A answer my argument?** A's version cures what mine left open: ruling a `Cylinder` along the vector whenever the *travel* reads Zero fails on very thin plates. With 1 nm of travel over a 1 µm rise, a 1 cm radius misses its rim by 5ε. The reading in 1 cures it too, since that wall reads as not round and is elliptic.

**Why I hold (`likely`).**
- **Spelling the lean zero loses the derivative.** `extrude` runs at `Dual`, and `[pure-model]` says error propagation is the same function at another scalar. Take a lean driven by a variable whose value is 0 today. The prism's centroid moves by half the top's travel, so its sensitivity to that variable is ½ per unit of travel. With the lean spelled zero the vertices, walls and caps all report 0, and nothing refuses. Ruled along `w`, the vertices and planes carry it, and the round wall is right to first order because `a − b` is second order in the lean. `a-revolved-cylinders-sensitivity-reads-one-end-of-its-leg` files this same class of defect in the revolve.
- **It moves what was written.** The top may shift by ε, all the error the run allows, where the exact answer costs nothing.
- **It adds a decision.** Ruling along `w` needs no reading of the lean at all; the one reading in 1 does all the work.

**What A's has over mine.** It is simpler to state, makes a near-zero `Vector` identical to the `Distance` door, and makes the smooth cap rim unreachable from `extrude`. Mine keeps that arm reachable where line walls lean today. If the derivative could be kept while the value is dropped, A's would be about as good, but that needs a value-to-scalar conversion of the kind `[unrepresentable]` calls suspect.
**Not run:** the `Dual` claim is by reading. A row seeding the vector's in-plane part at 0 and checking the centroid would settle it, and should be in the build whichever rule is chosen.

## 3. The spheroid's sentence

**Did A answer my argument?** A gives a reason for the difference: the spheroid's refusal has a recourse, "write `arc_to`", because "the sphere says the same locus within the band". I do not think that holds. In band means *between ε and K·ε*, so the sphere is there **not** within ε of what was written, and the recourse asks for a different shape by up to 10ε. Nor can someone varying the stretch factor through 1 follow it. The exact spheroid exists throughout.

**Position (`likely`): change it, as its own numbered question, not as a condition of this one.**
- The common rule: *a kind is chosen by form: the special kind where it is right to within ε, and otherwise the general one, which is exact.*
- It reaches further than the sentence: `SpheroidRadii` in open PR 10328, and the ellipse segment's refusal of a factor in band of 1 (`a-profile-segment-is-an-ellipse-arc`). OVOID should weigh it, so the two need not land together.
- If Ev keeps the spheroid's sentence, the elliptic cylinder still must not copy it; A and I agree on that. The doc should then not give the recourse as the reason.

## For the `[ev]` PR

- **Agreed, ready to state:** the kind, its right-section form, one mint, no refusal for near-round walls, a sketch-plane direction as "no height", and no maximum lean.
- **Is what is left Ev's?** 1 and 2 change no result by more than ε, and both rules store the same kind and are easy to swap. I would state the principle (the common rule above) for Ev and leave the reading and the ruling direction to the build, with the `Dual` row deciding 2.
- **If you must pick without another round:** A's gate with an elliptic wall in band is safe at `f64`. Its costs are the lost derivative at zero lean and the round-section ellipse.
