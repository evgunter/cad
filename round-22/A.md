Designer A, corner fork, round 22 (290bfa1831; lane notes be663389a8, 4d80fe9c39, e479cc20e1). Nothing run.

**1. A line read twice costs work, not soundness (likely).**
- **The certificate is a conjunction.** A pair certifies only when every cell pair read certifies. The strip's start copy and end copy are each read as a correct piece of the face, so reading it twice adds cells that must also certify. It can add refusals, never remove a crossing.
- **Each reader decides within one cell and places one copy of a line:**
  - `placed_line` wraps the line to the copy nearest the cell's middle;
  - `vacuous`, `meets`, `covered` and `line_on_side` read that copy against that cell;
  - departure and touch read that cell's presentation.

  None counts across cells: no parity, crossing count or winding sums over the window.
- **One reader to check: `sheets`' two-copies arm.** A cell straddling the overlap can see two copies of the extent. That arm must read conservatively (unknown, or split), never pick one copy and call the other half `Missed`. One print confirms it.
- **What a line in the strip actually costs is round 12's refusal:** a one-ulp cell at the end holding the line, under an exact reader. That is liveness. All 63 face-legs pass, so it has not bitten.

**2. The key: land N1 as the current means and file the strip rule (likely).**
- The third key states the principle truly, and my rule from round 21 is a special case of it.
- But it moves 63 face windows with no failing leg among them. Moving windows without a failing case is round 9's mistake.
- N1's `full_turn()` key covers every case that has failed. File the strip rule with the 63-row table as its record.
- **What would change my answer:**
  - a refusal traced to a line in the doubled strip on a face N1 does not seam-start, in the eight bodies or hosted;
  - or the two-copies print showing `sheets` picking one copy.
- **A straddling enclosure, under the third key** (the nodes at ±3.7e-14): the window starts at the line's bound on the face's side and ends at the other bound's copy a turn on. For a face above the line that is [line.hi(), (line.lo() + τ).lo()], conceding exactly the line's width at the identification.

**3. The landing state (N1, as real code):**
- **Readers:** the bullet's three-way reading at touch, reach, the cover's span, corner cut and the sheets. Main's two slacks (the vacuous touch's `few_ulps`, the cover's `inward`) stay, each named in PR 9588 with its removing row.
- **Windows:**
  - main's outward whole turn;
  - where the window would be canonical `full_turn()` and the face has a seam edge, start at the seam and end at SEAM3's near bound of its copy (INNER only there).
- **`sheets`:**
  - a pole or apex end, a hull of many, is kept out of the end fold;
  - a boundary without facts reads its periodic axes `Unknown`;
  - gated on row 3: ±turn, pole and meridian-straddle clauses, `f64` and `Interval`, mutants (a) to (d).
- **Pins:**
  - the revolved ball's half-turn clause is retired for rows 2 and 3;
  - the two-poles pin reads one turn wide, three ways, from any start.
- **Not in the unit:** the line cut, the near-end reader, CR_WINLINE, and snapping at the singular latitude.
- **Filed:**
  - the line cut D, with the corner on a held line;
  - the near-end reader;
  - the strip key, with the 63 table;
  - `sheets`' end type through `extent_of`, so a posed line's hull is never matched by bound;
  - the window as a count plus a value;
  - one value per line;
  - removing the two slacks;
  - main's `a-face-presented-in-no-cell-of-its-window-passes-silently`.
- **Then:** the eight bodies at all four ε and the hosted set on `oneround/corner-readings-land`, read past the pins.
