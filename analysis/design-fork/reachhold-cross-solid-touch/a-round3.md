# Designer A, reconciliation round 3

## Recommendation (likely, and now close)

**I hold the split, narrowed.** Between two solids, a point tie is confirmed and carries how each face pair leaves it, as the search needs; **no whole-link material side is read there**, and a shell with no curve or area tie is placed by one decided point. B's all-ties rule is a defensible final state; I rank it second for the reasons in 4.

By reading only; nothing built, run or committed.

## 1. The lens rows

**They remove one of my arguments and leave the others.** Checked: `crates/topo/src/link/lens_rows.rs` opens with exactly this configuration ("a rod and a bore of one radius whose axes cross, tangent at `p`"), read through `second_order::lenses` and `rest::one_material`. So "the stubs wait on an unbuilt reader" was wrong, and I withdraw it. I did not check its angles or that it reads two solids' faces together; B says the second is not wired.

What it does not answer:
- It is one configuration, as hand-built links. The row's other point classes are different vertex figures: a cylinder wall against planes at a corner, arc-bounded caps, the L-prism lobes, a rim through a node. Each is a reader of its own.
- B's own correction stands: `one_material` accepts any common winding, so two solids' links together can read Rest while both fill the space. The reader for two solids is not sound as it is.

## 2. Does the search need a reading at a point tie?

**Yes, a pairwise one; no, not the material side.**
- **Faces meeting at a corner:** no. Each face's corner is its own solid's tier 3 fact, and the angle between two faces at the shared point is read from their carriers.
- **Faces tangent there with overlapping corners** (a sphere's pole vertex on a plate; a vertex resting in a curved face): yes. That is the body's tangency, order two, and `[topology.tiers]` has the question refuse where no one holds the fact. Tier 3 is per solid, so between solids it can only come from tier 3′'s confirm of the tie: that the pair parts, and with which sign.
- The equal-cylinder nodes need neither: the two stubs' corners lie on opposite sides in the common tangent plane, and B's probe certified all 16 pairs with no cross-solid fact.

**What is left of the split:** only the composition. The search takes pairwise departures at a point tie. What it never takes is the verdict that the two solids' whole links cover the space around the point once. That verdict, and nothing else, is what the probe replaces.

## 3. Sided ties

**Accepted for curve ties and area rims, all six of B's points.** `Declared::confine` and `records_on_their_word` go, as B says.

**The equivalent for a point tie:**
- The search accepts a point tie as shared only as a *confirmed* tie: a value only tier 3′'s confirm can make, holding the point, the faces of both solids read there, and each pair's departure. An unconfirmed one is not shared, so the search refuses the meeting.
- Non-overlap is owed per shell, not per tie. The solid pair's verdict can be built only from a *placed* value for every shell of both solids. A placed value has two constructors: a sided curve or area tie naming a face of that shell, or the probe's decided point. No other way to make one exists, so a missing probe leaves the verdict unbuildable and the pair refuses.
- This is B's point 6 with "sided tie" read as "sided curve or area tie".

## 4. What held me, and what moved

**Moved:** the lens rows (1); and question 2, which shows the difference is smaller than I said in round 2. Under both answers a reading is taken at a tangent point tie.

**Held, by three things:**
- **A point does not cut a shell**, so there is no piece "beside" a point tie that differs from the shell. A side read there decides a whole shell from a neighbourhood of no extent. `[tolerance.epsilon]` levers a reading at the reach of what it governs, and the tracker already shows the strain: `a-point-links-fan-rim-carries-a-hand-written-hundredth` and `a-point-touchs-kappa-is-levered-by-the-carriers-radius-not-the-cells-reach` (both in `work/censusread/`, titles read, bodies not).
- **Need.** The whole-link reader between solids is one reader per vertex figure, open-ended over curved faces, with a known unsound case. The probe decides the same fact on every kind and exists (`clearance::buried`). Since PR 4057 a pinch is one vertex per cone and its lumps are separate solids, so the consumer of that reader would mostly be this case, where nothing needs it.
- **It is structural, not a fallback.** Which means places a shell is fixed by its ties before anything is read.

**What would flip me:** evidence that point ties within one solid (a void touching its outer wall at a point) need the same whole-link reader over curved faces often enough that it is built and made sound anyway. Then one treatment for every tie wins.

## Confidence

- Split over all-ties: likely, close.
- The search needs a pairwise second-order fact at a tangent point tie: likely, from the ratified text; not run.
- Sided ties for curve and area ties: likely. The placed-shell device: likely, by argument only.

Read this round: `/root/.local/share/cad-work/xs-round3/round2-b.md`, and the head of `crates/topo/src/link/lens_rows.rs`. No memory used.

