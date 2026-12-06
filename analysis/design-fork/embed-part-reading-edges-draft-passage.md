# Draft of the edited passage of `[topology.tiers]`, assembled from the two round-3 reports

Old text is on `origin/main`, `docs/DESIGN.md`, from "It asks what it asks of pieces that do not meet" to "taken as one from a right angle on." Sentences not shown are unchanged.

> It asks what it asks of pieces that do not meet: each part of either
> face's boundary that does not meet what they share (an edge with no
> vertex on it, a vertex off it) is more than the band from the other
> face, and so is the rest of each edge that does meet it, past where
> the edge first clears the band from each place it meets what they
> share (an edge that never clears refuses); and neither face lies
> wholly within the band of the other. It reads both as distances to
> the other face itself, never to the surface or the curve a cell lies
> on continued past it ([topology.census]). Each such part, and each
> such rest of an edge, is asked its least distance to the other face
> as trimmed, read on its own pieces: **[BOUND]**. More than the band
> clears it, and a reading inside the band refuses, naming the part,
> the face and the gap. This is a distance between pieces that do not
> meet, and it may refuse; between cells of the two faces themselves a
> distance only clears. A face is shown not to lie wholly within the
> band of the other by one point of it decided more than the band from
> the other face, and a part or a rest that cleared is such a point; a
> face refuses as within the band only where every point of it is
> decided so. Both are facts of the two faces, enclosed over the faces
> themselves whatever cells the reading refines, …

**[BOUND]**, choice 1 (leave as ratified): "bounded from below over that face's surface less what is decided outside its trim, and from above by points decided on the face, so nothing asks where on the face the least is attained"

**[BOUND]**, choice 2 (rewrite): "the lesser of its distance to that face's boundary, read edge against edge, and its distance to the face's inside: where the first is more than the band, the surface within the band of the part holds none of that boundary, so each connected piece of it lies wholly on the face or wholly off it, and one point of it says which"

**`[tolerance.measure]`**, choice 1: no change. Choice 2: after "never to a resolution chosen ahead of it", add "A reading that only builds such a bound keeps or drops what it reads on certified error, and asks no band of its own."

Not in DESIGN under either: placement's margin, on the `cell_region` row of `crates/topo/README.md`, landing with the code.
