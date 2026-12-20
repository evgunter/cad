# Designer A: where an edge that meets what two faces share leaves the band

## Recommendation (likely)

**Stop asking where the edge leaves the band. Ask two distances whose thresholds stand ε apart, so that no reading is ever taken at the band's edge.**

An unshared edge with an end on what two faces share is read as a **head** from each such end and a **rest**:
- **Head:** every point of it is within the band of the other face, *decided within ε*. Today's means: its greatest distance to that face is at most K·ε + ε, bounded from above by points decided on the face.
- **Rest:** more than the band (K·ε) from that face, exactly as a part off what they share is asked today.
- **The heads may not cover the edge.** An edge with no rest refuses (the present "never leaves the band").

The cut between head and rest is any point where both readings hold. The clause does not locate it, and it is not a fact of the body.

**Reason.** The clause is right about what it wants: the edge is within the band of the other face beside its shared ends and nowhere else. It is wrong to state that through a place, "where it first leaves", because that place is the level set distance = band, which no enclosure decides. The lane's stop is evidence of that. A certified statement about a threshold crossing needs two levels. The gap between them should be the least the model can mean, and that is ε: `[tolerance.measure]` says "the model defines its measures only to ε of boundary displacement".

The clause already has this reading kind, under "A certified pair of cells": a distance is "decided within ε where the proof concedes it beside what the cells share, and past the band where it stands a piece clear". The head is the conceded neighbourhood and the rest is the piece clear. So this is an existing principle applied, not a new rule.

## Premise check

- **The set** (statement item 1): confirmed. `Keyed::parts_beside` skips an edge whose key is on the other face or that has an end in `met`. So the edges to read are each face's unshared edges with an end in `met`.
- **"Whatever the reading concludes there decides two things at once"**: true only if the reading must conclude something about the piece holding the level crossing. Under the recommendation no such piece exists, and the two consequences separate (see "What it makes true").
- **"A valid body whose edge leaves tangentially, or where the distance has a kink, is refused"**: this follows only from a reading that needs a derivative's sign at the leave. A reading of values needs none.
- **Is the second distance needed at all?** Yes (sure). Take an edge e of face X that returns into the band of face Z. Its other face W usually also meets Z at e's shared end, as three faces do at any ordinary vertex, so e meets what is shared in both pairs and no part ask reads it. The lane's argument that some vertex also enters the band covers lines, arcs and planes only (not re-derived by me).
- **Provenance.** The bullet is agent text. It went to Ev as item 2 of PR 8521 and was approved in passing ("this is probably good, but some of the sentences ... are getting extremely long and ... confusing"). PR 8608 then shortened the sentences. What Ev accepted was the decision: the far stretch of such an edge is asked what a part is asked, and an edge that never clears refuses. I keep that decision whole. "Followed … to where it first leaves" is the means, and it is what I would change.

## The semantics

Let d(s) be the distance from the edge's point at s to the other face as trimmed.

- **What the present clause means (S):** the set {d ≤ band} is one run from each shared end, and not the whole edge.
- **Why S is not certifiable as worded:** at the run's end d = band exactly, on every valid body. This is not the measure-zero case of a part standing at the band; it is every edge.
- **What is certified instead (S′):** there is a cut b with d ≤ band + ε on the head up to b, and d > band past b.
- **Every body valid under S has such a cut** (sure, by continuity). Just past the run's end, d lies in (band, band + ε]. Put b there. The head is within the band up to the run's end, and the rest is clear because the body satisfies S.
- **Every body certified under S′ satisfies S after a boundary displacement of at most ε** (sure). The only thing S′ admits that S refuses is a head that rises above the band by less than ε and comes back.
- **What S′ refuses that S refuses:** every return into the band after the edge has been more than band + ε away. This includes the pinch at any depth.

## What it makes true

| Case | Verdict under the recommendation |
|---|---|
| Neck prism, d = 0.5·band, pair X/Z | Refused at that pair, naming the edge P–A, face Z and the gap. The edge is decided about 0.5 away and then decided 0.5·band from Z. Today nothing reads it at the pair. |
| Neck prism, d = 100·band | `Embedded`. |
| Edge leaving tangentially from a shared vertex (EMBEDCORNER's fillet junctions) | Not refused by this distance. d grows like c·s², the head is long, and both readings are of values. No sign is read at the tangency, so the order-of-contact limits of the walk do not enter. |
| Kink in d (nearest point moves from the face's interior to its trim) | No effect. Nothing is differentiated. |
| Control tongue (6e-7 rad, 1.7 cm in the band, ends 6 bands clear) | Valid. The head is 1.7 cm; its length is not read (`[topology.census]`: "its extent is not a number the census reads"). |
| Edge that reaches the band's edge and runs along it within ε before leaving | Valid. This is right: the same edge held ε/2 lower is a longer head, and ε/2 higher is an earlier rest, both valid under S. |
| Edge joining two shared vertices that bows into the band between them | Refused as a return if it was more than band + ε away before the bow. If it never was, it has no rest and refuses as never leaving. |
| Wobble: rises to band + 0.4ε, falls to 0.3·band, then leaves | Certified. S refuses it. The excursion is below the model's precision. |

**Refusals are one decision with one story** (`[tolerance.recourse]` (i) and (iv)): "this edge comes within the band of that face away from where they meet". Its arms:
- *Returns:* a point decided within the band past a point decided more than band + ε. Definite. Names edge, face and gap.
- *No rest:* the whole edge decided within band + ε. Definite.
- *Undecided at the budget:* typed as budget, as the part ask does.

## How it is read (final state of the code)

- **One ask over every unshared edge of either face.** The edge carries which of its ends are on what is shared. An edge with none has an empty head and is today's part. `parts_beside` becomes the special case, not a sibling.
- **Rest:** `part_distance::distance_to_face` over `PartAt::Edge` on the rest's span. This is unchanged.
- **Head:** one new reading, the greatest distance of a piece to the face, from above. For a point q decided on the face (a boundary point, or the centre station of a cell decided `Inside`), the farthest point of the piece from q bounds it. `Cover::range_about` already returns that far end. The head needs no lower bound.
- **The cut:** bisect the edge from each shared end. Extend the head while the upper reading holds, and take the rest from the first place the lower reading clears. Each is refined against its own threshold (`[tolerance.measure]`); no resolution is chosen ahead.
- Nothing is kept of the cut.

## Text I would change (`[topology.tiers]`, second bullet and one line of "How those distances are read")

Old: "An unshared edge that does meet what they share is followed from each of its ends on what they share to where it first leaves the band of the other face. The rest of the edge, past where it first leaves, is more than the band from that face. An edge that never leaves the band refuses."

New:
> **An unshared edge that meets what they share.** Such an edge is within the band of the other face beside each of its ends on what they share, and nowhere else. No reading places where a distance equals the band, so the edge is read as a *head* from each such end and a *rest* between or past them, and nothing asks where one stops and the other starts. Every point of a head is within the band of that face, decided within ε. Today's means: its greatest distance is at most the band and ε. The rest is more than the band from that face, as a part is. An edge with no rest refuses.

Added under "How those distances are read":
> A head is asked its greatest distance to the other face, bounded from above by points decided on the face.

The third distance's "a part or a rest that cleared is such a point" stands as written.

## Alternatives, as final states

1. **Keep "first leaves" and certify one crossing by a sign.** The piece holding the crossing is shown to have increasing distance. This certifies S exactly. It lost on three counts:
   - It needs the derivative of a distance to a trimmed face, which has kinks.
   - It cannot resolve where the slope is small. The control tongue's slope is 6e-7, and a tangential leave has slope zero, so it refuses valid bodies that the value readings pass.
   - All it buys over the recommendation is refusing wobbles shallower than ε, which are not facts of the model.
2. **Bracket the leave by length.** One undecided piece no longer than some length ℓ, with distance then within ℓ of the band because distance is 1-Lipschitz in arc length. It lost because at a shallow leave the pieces beside it differ from the band by ℓ·sin θ, which is below `f64` at the control tongue. It refuses a ratified-valid body.
3. **One undecided stretch with no bound on it.** Head pieces within the band, then any run of straddling pieces, then clear pieces. It lost because what hides in the stretch is whatever the enclosures' slack allows at the moment refinement stops: an unstated margin, with a return of any depth possible in it.
4. **No local minimum of the distance within the band, off the shared ends.** This is free of the band's edge but changes the meaning: it refuses a dip from 0.6 to 0.4 band inside a head, which the band cannot tell from contact, and it needs signs everywhere. Lost.
5. **Cut the head geometrically**, as the points within the band of the shared vertex or edge itself. This needs no leave, but the rest then starts inside the band at any angle under 90° and never clears. Incoherent.
6. **Do not ask it.** PR 8521 rejected this, and the reason stands: the same near-touch is refused or passed by whether the edge happens to touch a shared vertex. The lane's neck prism shows nothing else reads it at the pair.
7. **A wider gap than ε** (say half a band), which is cheaper at the cut. It lost because it admits a rise to 1.4 bands and a return to 0.6, which a part at 0.6 is refused for. The cost saved is only a logarithm (see below).

**Reversibility.** The gap is one constant and the head reading is one function. Moving to alternative 1 later adds a reading and removes none.

## Confidence

- The recommendation: **likely**.
- S is uncertifiable as worded, and S′ is certifiable for every S-valid body: **sure**.
- The head's upper reading is buildable from decided face points: **likely**. `range_about` exists; I did not prototype the reading.
- Cost is acceptable: **unsure**.
  - The rest starts ε/2 or less over the band, the part ask's worst regime.
  - For a leave at angle θ the pieces run roughly as (1/sin θ)·ln(length/ε) with box enclosures, and far fewer where a closed form reads the piece (a straight piece off a plane is exact today).
  - A shallow leave from a curved face may reach `RUN_CUTS`. That refusal is a budget one and truthful, but it is a feasibility risk for the EMBEDCORNER witnesses, and should be measured on them first.

## For the orchestrator

- **Not run.** I built and ran nothing. Statement items 3 to 6 (the neck prism, the line/arc argument, EMBEDCORNER, cost) are taken as stated.
- **Checkout is shallow**, so `git log -S` stops at a graft (`1af2aafb45`). Provenance is from PR 8521 and PR 8452 with their comments, and `work/embed/log.md` (2026-12-06 08:36Z).
- **Off the question, to file under EMBED:**
  - *An edge's distance to a face is asked once per face pair that holds the edge.* An unshared edge of X is also an edge of its other face W. Where both meet Z at its end, the same edge-against-Z reading runs in both pairs. It is a fact of the edge and the face. Cost only, no soundness issue.
  - *The stall stop* (`the-part-reading-has-no-stop-for-a-bracket-that-has-stopped-narrowing`) becomes more pressing. Every rest starts near the band's edge, so a rest that cannot clear should end as `Least::AtBand` does, not at `RUN_CUTS`.
- **For the `[ev]` PR,** the single question is: "May the head of such an edge be held to the band *decided within ε*, so that the clause never asks where the edge leaves the band?" The rule behind it is that a threshold crossing is certified between two levels, and the model's precision is the least gap.

Files: `/root/wt-fork/docs/DESIGN.md` (`[topology.tiers]`, `[tolerance.measure]`, `[topology.census]`), `/root/wt-fork/crates/topo/src/clearance/part_distance.rs`, `/root/wt-fork/crates/topo/src/injective/near_run.rs`, `/root/wt-fork/crates/geom/src/cover.rs`, `/root/wt-fork/work/embed/log.md`.
