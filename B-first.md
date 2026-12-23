# Designer report: smooth corners at a shared vertex

## Recommendation

**Read each smooth corner as two pieces, cut at the vertex by a ray into the face, and let every pair of pieces have its own separating plane.** All four poses then part at first order. No rim's bend is read, no new separator is needed, and tier 3 keeps no new fact. (likely; the geometry is sure)

The rule behind it: *two faces that share a vertex alone, and leave it with no common direction, always part at first order.* Cut each face's sector of directions there into pieces narrower than a straight angle. A plane through the vertex then parts every piece of one face from every piece of the other. One plane need not part the whole faces.

It lives in the presentation of a plane face's corner in `injective.rs`, beside the cut that corners of two straight edges already get. It is mostly an implementer's job. The part for Ev is two sentences of the README (end of the next section).

## Premise check

1. **"A plane through `V`: only `x = 0` does" is true of whole faces only (sure).** `first_order` already asks "every piece of one face against every piece of the other, each pair under a separator of its own". The row's second-order part follows from reading each face whole.
2. **This case was already solved for straight rims (sure).** PR 7627 reads a plane corner of two line edges as two pieces, whether convex, straight or reflex. Its witness is this geometry with lines: two walls crossing square at one shared vertex, each with a straight run through it. Its row records a probe in which a straight corner against a straight partner certified on four of four piece pairs.
3. **What is missing (sure from the code, not run):**
   - Two arcs at a straight angle are read as one run through the vertex (`alone_run`), which only `x = 0` could sign.
   - A reflex corner of two curves is refused as `Structural`, on the ground that "a plane through `V` signs no sector past a straight angle". That holds for one piece, not for two.
4. **Which way a rim bends across `x = 0` does not matter here.** It is a fact about a plane the proof chose, not about the body.

**Text to change** (`crates/topo/README.md`, "The embedding question"). The proof's-tangency bullet says the proof "reads the cell another way, as one curve through the vertex". PR 8624's body has that wording as designers' text, which Ev approved. I would make it "in pieces, or as one curve through the vertex", and add:

> At a vertex two faces share alone, each leaves in a sector of directions. Where the sectors have no direction in common the faces part at first order, however their rims bend: each sector is cut into pieces narrower than a straight angle, and each pair of pieces has its own plane. What is conceded there is how far the shared vertex lies off each face's own corner. It is the whole distance, as tier 3 decided it, and never only its part square to a separator.

## The design

Terms: `f`, `g`, `x̂`, `a`, `b` are the row's. `θ` is the angle between the planes. The *run* is tier 3's reach of a face from `V`, which the code already uses to turn a sine into metres.

1. **Cut.** At a vertex shared alone, a plane corner that is not decided convex is cut by the ray along the sum of the two rims' inward normals (PR 7627's ray). Each piece is a quadrant with one side on the cut and the other leaned just behind the rim's tangent. `present_vertex_corner` already builds this for a line and a curve.
2. **Part.** `wedges_apart` picks a plane for each of the four piece pairs, and the existing sign and margin readings decide it. On a plane face the rate of a plane separator along each axis is constant, so the sign holds over the whole piece.
3. **Otherwise nothing changes.** If two pieces share a direction, no plane parts them and the pair is not certified. That is a tangency of the body, tier 3's to read, or a crossing.

`alone_run` may then have no use on planes: at a vertex shared alone, a piece's best sine is at least the whole corner's. Try removing it rather than keeping two readings. (unsure: `tied_apart` may still need the run)

## Why no crossing pair passes

1. **The pieces cover the face.** Within a cell where each rim stays in its quadrant, nothing else bounds the face there, so what lies outside both quadrants is not face. This is `present_vertex_corner`'s argument.
2. **Exact vertex.** A common point lies in some piece of `F` and some piece of `G`. That pair's plane gives it both signs unless it is `V`.
3. **A plane exists exactly when no direction is shared.** Two closed convex cones, each narrower than a straight angle and meeting only at their tip, are strictly parted by a plane through it. If they share a direction, no plane does it.
4. **Stored vertex off a corner.** Slide each piece so that its corner sits on `V`. The rates do not change, so the slid pieces meet at `V` alone. The real faces are therefore a move of at most ε per piece away from faces that meet only at `V`.

## What I tested

A numerical script on the row's formulas, not the kernel. "Leaned" uses the code's quarter lean.

| | pose 1 | pose 2 | pose 3 | pose 4 |
|---|---|---|---|---|
| least sine off its plane, over the four pairs | 0.068 | 0.302 | 0.577 | 0.224 |
| the same, leaned | 0.054 | 0.245 | 0.492 | 0.181 |
| rims stay in the leaned quadrants out to | 0.53 m | 2.5 m | 0.5 m | 0.5 m |

- `G` flipped onto `F`'s side, a real crossing: refused in all four poses.
- 20,000 random pairs of plane sectors, 0.1 to 6.1 rad wide: "all pieces part" agreed with "no shared direction" every time. 4,792 of the parted pairs had a reflex corner.

## The neighbours and limits

- **`G` moved by `h` along `+x`.** The faces overlap along the common line by exactly `h`.
  - *`h` past the band:* `G`'s rim ends lie `h` from `V`, so tier 3's end check fails. The reading must take that recorded distance and refuse where there is none.
  - *`h` in the undecided band:* that distance is undecided, so it refuses.
  - *`h` decided within ε:* certified. What is conceded is the shared vertex's own error. The sign of the overlap is never read.
- **The trap.** A corner spelled from a rim's end, with only its offset square to each separator read, lets through `h` up to 1.42ε (poses 1, 2, 4) or 1.73ε (pose 3). `present_curves_corner` spells its corner from the first curve's end today, so on a finished body only tier 3's end check stands behind it. Hence "the whole distance" in the text. This deserves a must-refuse row at 1.2ε.
- **Both faces off `V`.** If each is off by up to ε, the overlap can reach 2ε. That is today's rule (each error held alone, not summed), not a new one.
- **`θ` to zero.** The least sine falls as about 0.39θ (leaned), and the cell need not shrink with it. The pair refuses once the two sines times the run are not decided past K·ε. No smaller cell changes that, so it should refuse at once, naming `V`. At `θ = 0` the sectors share directions and this reading says nothing.
- **A consequence Ev should see.** If `V` is a full ε (1 nm) off `G`'s plane, the planes' common line misses `V` by ε/sin θ. For pose 1's bends:
  - at `θ = 1e-4` the faces meet over 4e-11 m, 0.01 mm from `V`;
  - at `θ = 1e-6` they meet over 4e-7 m, 1 mm from `V`, and with a run of about 0.1 m the pair may still certify.

  They cross no deeper than ε, since a move of ε parts them, but the crossing is longer than ε. The module docs already concede this at every such corner ("no farther than ε over the lesser departure sine"), and it fits PR 9952's "no limit on length". If "by more than ε" is meant as length, that is a separate question about every corner, not this one.
- **A bend grows.** The cell shrinks in proportion to the rim's radius. Where the rim comes back to the common line it is outside that cell, and those cells are read by distance as any others.

## Alternatives

- **Read the common line itself.** A common point must lie on it, so show that each face holds one side of it.
  - *For:* it takes two signs (each rim's direction against the other plane) and one distance, the overlap, and it measures the row's `h` directly. It is sound for planes and is my second choice.
  - *Against:* it is a new kind of proof beside separators. It cannot read a rim that runs along the common line, as at two box faces meeting at a corner, so it would sit beside the planes rather than replace them. On curved faces it needs a further argument that their common curve is one arc.
- **A curved separator**, `x = M·(ψ_F² − ψ_G²)`, where `ψ_F`, `ψ_G` are the distances off the two planes. It parts the poses at second order for `M` large enough. But `M` has to be chosen from the bends, it reads a tangency the body does not have, and it fails at reflex corners.
- **A tier 3 fact for the pair.** First order settles the side, so there is no tangency to keep (PR 9070's rule). The question would still have to prove the faces apart over the cell.
- **Keep refusing.** Coherent, but it turns away ordinary rods and bores for a limit of the proof.

All are reversible. The recommended one adds no fact and no type.

## Confidence

- The four poses part at first order in pieces: **sure**.
- No crossing passes, on planes: **sure** of the argument, **likely** for the code, since each reading's ε concessions need checking against the cut.
- This closes the ten pairs: **likely**. I did not build or run it. I also did not check cells beside `V` that do not hold it; they should clear by distance after splitting.
- The same cut serves plane and cylinder pairs with no common direction at `V`: **likely**. Quadrants exist on cylinders, but the signs are then enclosures and not constants.

## For the orchestrator

- **Errors in the brief:** only the "one plane" premise above. The arithmetic in the pose table holds up.
- **Not covered:** the six further pairs in `a_trace_between…` with rims tangent to one line. They share a direction, so they are ties.
- **Rows to ask for:** the four poses; each with `G` flipped; `h` at 0.5ε, 1.2ε, 2ε and 1 mm; a reflex corner of two arcs; `θ` just above and below the margin.
- **Independence:** I read main at 12f52b1ff, `embedgate/gate`, the merged PRs you listed, and merged PRs 7627 and 8624. From `work/embedcorner` I opened four other rows, all on your branch, and saw the folder's file names. I opened nothing on your exclusion list.
- **Clone:** it is shallow, so provenance comes from PR bodies and not from `git log -S`.
