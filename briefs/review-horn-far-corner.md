# EMBEDCORNER: review of horn-far-corner (PR 9614), first review of a sequential DUAL unit (letter M)

**What you review:** PR 9614, `embedcorner/horn-far-corner`, frozen head `95347eee9d` (base main).
Row: `work/embedcorner/a-horns-line-read-from-both-ends-keeps-its-reach-past-a-vertex-alone.md` (P1).
Implementer brief: `briefs/horn-far-corner.md`. Common terms: `briefs/review-duet-common.md`.

The unit changes `present_plane_corner`'s cut at a vertex shared alone. Guards (2)
(walls beside) and (3) (a second corner read by `corner_reach`, edge `O′`) used to
pass only when nothing was there (`beside.is_empty()`, `second.is_none()`). They now
pass when every wall beside, and `O′`, lie strictly past `V`'s line `x = vx` on `E`'s
side, tested with `wall_past` at `Side::XLo`/`XHi`. The implementer says it changes
what the cut presents (the cut and its `Zero::Point`), not which arm
`present_corner`, `present_plane`, `beside_curve`, `graph_read` or a separator picks.
The doc at guard (3) carries a corrected argument (the row's version assumed the
region `Q` lies inside `R`).

## Claims to falsify

1. **The relaxed cut is sound.** A wall beside or `O′` read strictly past `x = vx`
   in `R` leaves `R` beyond `V` free of boundary, whether the line leaves `V` (`XLo`,
   vx = 0) or arrives at it (`XHi`, vx = 1). Is "strictly past" decided over the
   whole of each edge's run in `R`, with certified rounding, at both scalars? What
   about an edge that enters and leaves `R` more than once, or a wall whose run in
   `R` is split by the cell? A face with boundary on `V`'s far side in `R` that the
   cut still presents as cut is a MAJOR.
2. **Guard (3) refuses no valid face** that passes (1) and (2), including when
   `O′`'s run leaves `R`'s x-span or `F′` is the crossing point. Check the corrected
   argument at the guard line by line; the implementer says mutant M1 (drop (3)'s
   test) can only red on a self-crossing boundary. Is that right, and is a guard no
   valid face trips worth keeping with that note?
3. **Relaxing guard (2) is sound:** walls beside have no vertex in reach, and being
   strictly past `V`'s line keeps them off the segment. Can a wall beside reach `V`'s
   line through a vertex just outside reach?
4. **The witness moves for this reason.** The two Interval cells of
   `a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose` now read
   Embedded; the gate measure (branch `embedcorner/horn-far-corner-measure`, on PR
   9515's head merged into the gate, not current main) shows the new tests passing
   at both joints. Is it this cut, not some other path? Is a measure on PR 9515's
   head plus the gate a fair stand-in for the gate after this merges?
5. **The 1e-12 re-pins.** The mirrored cell was re-pinned `AcrossEdge` because main
   alone already reads it that way (probe 50536912800); a hundred units out now
   reaches across edge `37v1`. Check the probe claim and that no pinned refusal
   moved to `Embedded` other than the witness's own two cells; no verdict moved from
   `Crosses`.
6. **Interaction with PR 9617** (`embedcorner/horns-tip-to-tip`, in review at the
   same time): it adds a wedge read at the end of `present_plane_corner`, guarded on
   `beside.is_empty() && second.is_none()` itself. The two PRs conflict in
   `injective.rs`. Say whether this PR's relaxed guards change any premise the
   wedge relies on once both are in (read 9617's diff, don't review it).
