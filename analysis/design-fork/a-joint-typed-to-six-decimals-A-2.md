# Designer A, round 2

**New this round: reading and arithmetic only.** My second probe never left the build queue, so nothing in it ran (listed at the end). "Aligned" and "opposed" describe the two faces' outward normals at the edge: aligned is a wedge near π, opposed one near 0 or 2π. K·ε = 1e-8 at ε = 1e-9.

## 1. What check 4 asks near π

**Position.** C's sentence is the principle: *tier 3 refuses an edge only where its two faces do not part*. My "aligned, so nothing more is asked" is the means near π. B's `m` is the right reading of the *class*, asked for by whoever needs the class.

**They do give different verdicts, on two kinds of input.**

| Input | A | B | C |
|---|---|---|---|
| Aligned, `m` between ε and K·ε: a line into an arc of radius 1, off by θ = 1e-4, so `m = θ²/2κ` = 5e-9 | legal | B's *interim* refuses ("unchanged: the sliver band"); B's final state is legal | legal |
| Aligned, one face 4e-9 wide (say, a strip cut down to that) | legal | legal in the final state | greatest distance is about 2R = 8e-9, in band: refuses |

- **The first row matters.** B's interim would keep refusing some joints typed to 4 decimals, which main builds. I infer that much of PR 10099's drop there (140 to 93) is this band; I did not measure it.
- **The second row is where C's means misses C's principle.** Two faces that run on in opposite directions hide nothing, however narrow one is. Reading the run there lets a cut refuse an untouched edge again, which is the defect of case 2. So near π, do not read `R`.

**What moved me.** C showed that I had stated a case split where there is one principle, and that my split has a pivot at a right angle. C is right. The pivot is harmless for faces wider than about the band, since both sides of it are legal there. For a face narrower than that, a right-angled edge is legal just past the pivot and refused just before it. No description of this *joint* settles that. It is a question about faces thinner than the band, and I would leave it with the embedding question, which already levers at the narrower run (Ev, PR 7456).

## 2. What the embedding check may rely on

**Position.** Check 4 keeps a fact of its own, `Open`: *the faces leave this edge to opposite sides; turn and tangency not told*. It concedes no rate. The conclusion still follows, by a different separator.

- **Why it follows.** Take the plane through the edge that is square to the faces. Near π each face leaves it at first order at a rate near 1, on its own side. That parts them strictly, and uses neither the turn nor the bend. The facts file asks for the argument to be "remade from the parting". It need not be: the parting between *surfaces* is not what separates these *faces*.
- **What must change in `injective.rs`.** `tangent_along` must not accept `Open`, so `end_parted` and `seam_parted` never concede its rate. `first_order` already goes on to planes through the shared cell where the carrier arm is barred, and then to the shared edge's graph. Only the second-order seam arm is lost.
- **The risk is completeness, not soundness.** Along a *curved* edge no single plane holds the edge, so the pair rests on the graph separator (`graphs_part`). If that does not close, the gate refuses a sound body. Straight struts should be safe; revolved rims are the case to measure. *Likely*, not shown.
- **My round-1 probe is weak evidence here.** It labelled the in-band and mixed edges `Seam`, and left the rest as main's creases.
- **Cusps and slits need care too.** `EdgeClass::End` concedes a zero rate. With point 4's signed bend, an end may lean the wrong way by up to θ²/2κ. The kept fact must say that this lean is within ε. That matches C7's rule that a lean under ε against a crease contradicts nothing.

## 3. What lands first

**Position: no interim form. Hold PR 10099, and land a slice of the final state.** My round-1 probe suggests the slice is small: the structural selector exists (`SharedRow`), and stating it built every valid sketch.

1. The shared-row certificate stops refusing a row whose class is not told.
2. Sweeps state the row (`rest_shared_row`), and `rest_by_wedge` goes wherever the row is admitted.
3. Check 4 passes aligned edges and keeps `Open`; `injective.rs` reads it as in point 2.
4. Then PR 10099's run and bend come in for opposed edges, and for class readers such as the fillet.

- **Against `OnPair`:** it is the form Ev removed. The facts file adds that some ten doors re-ask the rule on it, and that it goes stale when a face widens. It costs more than the real thing.
- **Against `Intersection` with a witness that owes incidence only (B):** a witness is the form for a curve that must be found by its margin. Waiving the margin makes one form mean two things.
- **Against landing PR 10099 with its near-π arm out:** acceptable *after* step 3, not before. Check 2's transversality of a stored witness would still read the face's width, which is case 2.

**Two corrections to my first report.**
- I said case 2 needs a new lane for a line on a plane. For a *swept* strip it should not. In every sketch both plane walls' struts were stated without a refusal, which also answers C's open doubt about `harmonic_row` for extrude's walls. A shared row is untouched by a cut. The lane is still owed for edges that a boolean or split makes between two planes. The strip itself is not run.
- C's repro (`EdgeCertification` refusals on main after an intersection with a brick) shows case 2 is a defect of main today. "Nothing is broken while PR 10099 is held" is therefore too strong. That is a reason to bring this slice forward.

## 4. The bend's sign

**Position: signed, for opposed edges. It follows from this question and is not a separate one.** C reached it independently, for the same reason: thickness is what is asked.

- **Input that shows it:** a slit or blade whose sheets open by curvature, κ = 1000, R = 1e-3, θ = 1e-6. Signed, the sheets part by about ½κR² = 5e-4. Unsigned, `m` = θ²/2κ = 5e-16, so it would be refused. At θ = 0 the same body is a legal cusp.
- **It does not reverse PR 9727.** Its unsigned bend answers "could a move within the band make the surfaces tangent?", which is the class. It stays unsigned there. Check 4 now asks another question.
- If the sheets lean *into* each other first, the lean must be within ε, and they must then open past the band.

## 5. Mixed edges, and the sketch's own joint

- **Mixed edges: a consequence, to be named to Ev.** For a curve known in advance and aligned all along, crossing at one station and smooth at another is legal, since neither reading is asked. Ev accepted refusing them in PR 4907 on being told that it cost nothing today, saying to look again if a case came up. For a *witness* edge the refusal stays: a change of class can mean it runs through a node of the section with no vertex there. An edge that is aligned at one station and opposed at another still refuses.
- **The sketch's joint: the same principle, a separate decision.** A joint that runs on is legal whether or not its turn is told, and one that folds back is asked. I had missed this. At 8 decimals the profile refuses 135 of 180 sketches, and C's printed samples are this gate. It is a different owner and page, and must be checked against what reads the recorded tangent joint: the `unproven-coincidence` lint and the fillet door. It should not hold up the slice above.

## Whether my argument was answered

- **"The description must not hang on the class":** all three agree. Nothing in the reports or the facts file weakens it.
- **"Aligned edges need no meter":** answered as to form, since C has the better principle. It holds as a verdict, by the 4e-9 strip.
- **"The class is not needed near π":** the facts file is the serious challenge, because check 7 does lean on it. Point 2 is my reply: it leans on a *concession* that it can do without.

## Recommendation, whole

*Tier 3 refuses an edge only where its two faces do not part. Whether their surfaces cross or touch there is a reading, taken by whoever needs it, and it is no condition of the edge's description or of the body.*

- A curve known in advance is stored by structural selector and certified by lying within ε of both surfaces.
- Near π an edge is legal whatever its turn, bend or faces' width, and is kept as `Open`.
- Near 0 or 2π the sheets must part past the band over the narrower run, with the bend signed.
- A curve found numerically keeps its margin, and refuses without it.
- An operation that needs a class asks for it, and refuses there if it is undecided.

Confidence: **sure** on description, near-π legality and signed thickness. **Likely** on the embedding argument, pending curved rims. **Unsure** on the witness margin's lever.

## Questions for Ev

1. **Should a finished body be refused at an edge only where its two faces do not part, so that a joint a hair off tangent stands as an ordinary edge?** This keeps PR 9727's definition of a crease, and reverses its consequence that an edge which is neither crease nor tangency refuses. A named consequence: an edge along a known curve that crosses at one place and touches at another also stands (PR 4907 refused it).
2. **Should a sketch's joint follow the same rule?** Can be answered later; nothing in 1 waits on it.

On yes to 1: the slice in point 3, then PR 10099 re-scoped. On no: PR 10099 lands as built, and sketches typed to 5 or 6 decimals refuse.

## Not run

- Check 7 with no class given at gap edges, on extrusions and on full and partial revolves.
- The 5e-7 strip, split and subtracted from 0.5 down to 4e-9 wide.
- `Interval`, `Sym`, other ε, STEP, offset, and every test suite.

The unrun, uncompiled probe is `/tmp/claude-0/s/029925361838/scratchpad/desA/probe-round2-unrun.patch`, with `/tmp/claude-0/s/029925361838/scratchpad/desA/zz_probe_round2_unrun.rs`. My waiter is stopped and the worktree is clean.
