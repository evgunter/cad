Reconciliation is over: after round 4 all three of you sign one read (edges cancel; every point off the mesh winds 0 or 1; along each triangle 1 just behind and 0 just in front; touches pass; no middle condition). The same text goes to all three. Two things, in one reply of at most 55 lines.

**1. The clause as it will stand in `crates/mesh/README.md`** is below, in that page's own layout (a bold sentence, then bullets). Say "signed", or name the words you would change and why. The promise paragraph also gains: "`tessellate` returns that mesh, as it returns any closed mesh that keeps the promise: closed is every edge used as often one way as the other."

> ## A solid's mesh bounds a region
> 
> `[mesh.boundary]`
> 
> **A solid's mesh bounds a region when every edge is used as often one
> way as the other, every point off the mesh winds 0 or 1 about it, and
> along each triangle the mesh winds 1 just behind and 0 just in
> front.** A point's winding is how many times the oriented mesh wraps
> it: material is 1 and outside is 0. This is what `topo` says of a
> solid, read on its mesh.
> 
> - **A crossing fails, and so does a sheet counted twice.** Where two
>   sheets cross, some point winds 2 or −1. A sheet counted twice winds
>   the same on both sides of its triangles.
> - **A solid that touches itself passes.** An edge may carry more than
>   two triangles, and triangles may touch along a line or at a point:
>   a solid that touches itself there, as `[topology.tiers]` admits,
>   meshes so.
> - **The mesh carries what the read needs.** Each patch names its
>   solid, and the mesh its δ.
> - **The read is exact, on the coordinates a file holds.** It reads no
>   ε, no body and no shell's role. Corners are matched by coordinate,
>   as a reader of the file matches them.
> - **It is asked of each solid apart**, as the kernel asks embedding
>   (`[topology.tiers]`). Solids of one body may touch or overlap, and
>   the read says nothing between them.
> - **No volume's sign is read.** Two sheets can cross while every sum
>   stays positive.
> - **`tessellate` does not read it.** A mesh within δ of a body thinner
>   than δ may cross itself, and the viewer draws it.
> - **The STL writers take only a mesh that passed**, by type, and
>   refuse typed, naming δ, a point, its winding and the faces around
>   it.
> 

**2. Your final `## For Ev`, whole.** Your earlier ones were written before rounds 3 and 4, and the owner reads on a phone: write the section again in full, consolidated, as it should be forwarded (designer.md §5: the recommendation first, the premise check, terms defined, what a refusal says, the owner's reservation, what is left to the owner to rule and which way you lean, what is left possible or unmeasured, the ratified text you would change, confidence on each load-bearing claim). No new positions; at most 45 lines; unsigned. It replaces your earlier section in the PR, verbatim. Known since you last wrote, for accuracy: the rod's δ ladder was MEASURED (at δ 0.03 the whole is +0.0967, every sign read passes, and 14 of the cavity's 16 corners lie outside the outer 14-gon, the worst by 0.0151; with a 64-sided cavity at 0.999 the signs pass from δ 0.01 and it pokes through down to δ 0.002); "a closed manifold" was the problem statement's phrase, not the README's; which gate path admits the coincident run, and whether that body holds a contact record, is being read now and will be filed on `topo`'s slate, so state the `[open.self-contact]` collision as found, not settled.
