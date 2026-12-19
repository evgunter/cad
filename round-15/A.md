Designer A, corner fork, round 15 (brief 196ae6cf2f5; lane 0632b068d0f). Nothing run; this reads the brief and the lane's report.

## For Ev

**The near end is right, and the build applies it half-way (likely).**
- The near end needs every side that lands on a line to land at the line's near bound.
- The walk's own cuts were meant to do that. The window's ends do not: here the window ends a few ulps past the line, so every cell along the line straddles it, and the near end correctly says "not on the side".
- The fix is in where the window ends, not in the rule.

1. **Build, not rule: (a), but the side to fix is the window's end, not a split (likely).**
   - Both stuck sides are window ends, not cuts the walk made:
     - the cone's v.hi is 1.57e-15 against the apex line at 0;
     - the box's u.lo is a few ulps past −0.225.
   - **Change 1, the window.** A window end that bounds the face at a boundary line goes at that line's inner bound, the face's side. That is round 13's inner end, carried from the whole turn to every window end that is a line.
   - **Change 2, the walk.** Where a walk-made side still falls strictly inside a line's enclosure, the split cuts at the line's near bound and does not present the strip between the bounds.
   - **Why change 2 is not D:** at `f64` a stored line is a point, so no side can fall strictly inside it. Change 2 fires only on lines with width (`Interval`, posed), where D was never measured to fail (likely).
2. **The dropped strip is the line itself, and the line is read as a side (likely).**
   - After the cut, the line is the side of the cell beside it. That side is the line's near bound, which reads "holds" three ways.
   - So the contact along the apex line, and along the box edge across it, is read where every boundary is read: on that cell's side, by the touch, vacuous and departure arms, and across a shared edge by its departure arm.
   - Nothing between the bounds needs its own reading: that width is what the bullet concedes.
   - The crossing guards (the three ball guards) are what prove nothing is lost.
3. **The window end does not come from round 13's whole-turn form (likely).**
   - Neither axis is a turn: the cone's v runs along the ruling, and the plane is not periodic.
   - Most likely it is `window_of`'s row allowance pushing the extent outward, the same as the seam window's 3.01e-15 earlier (unsure until printed).
   - It should not lie past a boundary line. "Any superset" is sound for a window, but with exact side readers a window end past a line leaves the line inside every boundary cell.
   - **Guard:** non-periodic axes and seam starts only. 3a's unsoundness came from snapping a window widened on purpose (a whole turn where a parallel falls to the floor). That window stays as the walk gives it.

## For the orchestrator

- **Next build:** r13 as it stands (SEAM2, INNER, NEAR), plus:
  - **CR_WINLINE:** on a non-periodic axis, a window end that the face's extent ends at a boundary line goes at that line's inner bound, with no allowance past it. Whole-turn windows are unchanged.
  - **CR_NEARCUT:** a split whose side would fall strictly inside a line's enclosure cuts at the line's near bound and leaves the strip unpresented.
- **First, one print on the stuck leg:**
  - the cone's v window end and where it comes from (allowance, or a line's enclosure);
  - the apex line's stored enclosure;
  - the same for the box's u.lo and the edge at −0.225.

  If the apex line is exact at 0, change 2 does nothing on this leg, and change 1 alone should finish it.
- **Legs that must finish and hold:**
  - the cone top, all 30, at both scalars, and both turnings timed against r12's 6 s;
  - `a_nodes_corners_hold`, 16 legs;
  - the wedge–collar, 5 poses at `f64` and `Interval`;
  - the rod (16);
  - the pole-cornered window;
  - the three ball guards.
- **Because change 1 moves window ends,** also rerun the bodies that went unsound under 3a (shard 4 at `Interval`: the ball at the base cut's rim, the lune's cavity sphere, the base tipped through a cut cone, the torus caps, the three-arc rim, the pole ball, the revolved ball, the box corner, the fat ring). They must stay sound.
- **Then** the eight bodies at all four ε, and the hosted set.
- **Confidence:**
  - likely that the window end is the cause;
  - likely that the line read as a side certifies the strip's contact;
  - unsure that change 2 is needed at all on this leg (that depends on the print);
  - unsure that change 1 is sound everywhere until the shard-4 rerun.
