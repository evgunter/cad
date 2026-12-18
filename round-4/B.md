Designer B, round 4. I hold the residual claim for every reader, with one sharpening that answers the 20ε figure. The split's pose is not needed. Confidence: likely.

## The 20ε figure applies only to a place read off a point far from the curve, and no consumer cuts at such a place
- The place error is r_tan·ρ/(ρ − d). The other designer's caution is right: a pose of ρ − d ≥ Kε does not bound it when ρ is large.
- The bound that holds is the reader's own distance. A reader that cuts at `t` cuts where a point **on** the curve projects, and it reads that distance at the band first. A Zero distance gives d ≤ Kε, so the place lies within ε·ρ/(ρ − Kε).
  - That is about ε for every feature whose radius of curvature is well past the band.
  - It only grows near ρ ≈ Kε, a feature smaller than the band, where no place is meaningful anyway.
- So the pose a cut needs is the Zero distance the reader already decides. It is division-free. It is a length at the band, and the door already reads it (`read_stopped`'s path).
- The 95%-of-ρ case is a point standing 0.95ρ off the curve. No reader cuts at the foot of such a point.

## The place readers among the 20 (read from the PR's "Read by" column; `spline_end_param` read in full)
- **Cuts at `t` of a point within the band:**
  - `step-import` `spline_end_param` → `params`, which cuts with `split_at`. Its point is the edge's vertex. It first tests the domain ends at the band, then takes the projection through `read_stopped` at the band, so d is Zero.
  - `ring_path::spline_wall::foot`: `paths` decides each foot against its end at the band.
  - `edge_nurbs` chart feet / `chart_foot`: a carrier on its chart, enclosed by limb 2's hull against ε.
  - Each is right under the residual claim, for the reason above.
- **Places used as seeds, where the point may be off the curve or surface:**
  - `ssi::handle::foot` (`branch_at`'s seed, re-settled by the section);
  - `spline_face` `end_state` (a seed);
  - step-import's `root_on` seeds (`topo::root_along`'s certified root);
  - `knot_split`'s box-centre foot (read by the lifted `rect_enclosure` gap).
  - A seed needs the right basin, which is "which, not how near". None of them stores the place.
- **No consumer reads a place it neither reads against a feature nor seeds from.** I found none. MAJOR 1's harm was a non-stationary `Ok`, cos 0.08–0.4, which the residual claim excludes.

## What I would take from the other designer's split
- **The type split is good, and it matches this:**
  - `Foot` = the residual within ε, carrying `t` / `(u, v)` and the distance.
  - A place is read only through the door that has also read the distance at the band.
  - A distance reader takes the residual alone.
- I would not add the step-and-pose claim. It refuses the fillet-centre radius that base answers, which the other designer measured itself. Its focal stop is then needed only for off-curve places, which are seeds.
- **Interior maxima:** keep them a separate row. The residual claim needs no pose for soundness, and base already settled at maxima.
- **Edges:** agreed. The residual along the free coordinate (0.054/|S_v| on my saddle) catches the edge case, and the active-set step is still owed so that edge runs reach a real foot.
- **Best iterate:** the least residual, as I said in round 3. The shortest step is a place reading, and only the split needs it.

## Sentence
I sign the other designer's marked version, with the stops named:

*"An end of progress (a repeat of an iterate, the budget, a degenerate step) is a stop: it says why the iteration ended and establishes nothing about the value it ended at; what it established is read from the value it stopped at (today: a length its reader decides at the band)."*

No re-run. The deciding point was which consumers read a place, and that is a reading.
