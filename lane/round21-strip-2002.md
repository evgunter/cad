(corner-readings lane) Read A is done; B (the landing branch) starts now.

ANSWER: YES. Under N1, many faces have a line in the strip read twice and are not seam-started. Counted by (test, leg body, face): 63.

The full table is R21-STRIP-TABLE.txt on oneround/corner-readings-probe-r14 @ 5c9921c018. The script that built it, R21-STRIP.py, is beside it.
- Method: τ is exact (50-digit decimal). The strip is [lo, hi−τ] at the start and [lo+τ, hi] at the end; a line counts if its enclosure overlaps the strip.
- Every window in the table is u (0, 6.283185307179587), so the start strip is [0, 6.43e-16]. No line fell in an end strip.
- Sources: CRNEARLINE lines (no line at either end) come from the N1 logs. Lines that hold a window end come from N2's CRSEAMA prints; the windows are the same before the key acts, so those lines exist under N1 too. "Seam-started" means a CRSEAM3 print for that face in that leg under N1.

Faces WITH a line in the strip and NOT seam-started under N1 (read twice):
- nodes (on/off the grid, ∪, every pose): 3v1, 4v3, 5v3, 5v5, 6v3, 7v3, 8v3, 9v3, 10v3, 10v5, 11v3, 16v1, all u. Their lines are wide enclosures straddling 0: as built ±2.7e-15 to ±7e-15; mirrored ±2.5e-14 to ±3.7e-14. Some also have a line at exactly 0, or one at 1.6e-16 to 2.0e-16. These faces have no seam edge, so N1 leaves them on main's outward turn.
- cut rod and stub (∪, rod∖stub, stub∖rod): 7v3, 8v3, 9v1, 11v5 (line at 0, one at 4.2e-17) and 6v3 (4.2e-17).
- torus cut off its axis: 3v1 and 5v1 (line at 0), 4v1 and 8v1 (line ±1.78e-15).
- two-poles ball 3v1 (line [0,0]).
- the f64 lunes 1v3, in the revolved ball and in rows 2–3 (line [0,0]).

Faces with a line in the strip that ARE seam-started (fine):
- cone top: 6v3 at 1.5e-16 and 2.0e-16; 4v5 at 5.6e-17 (80° legs).
- pencil 4v1 and 7v1: 0, 3.3e-16, ±1.4e-14.
- the ball guards: 5v7, 9v1, 4v5 (line at 0).
- the one-face revolved ball 2v1 (line at 0).

Faces with only the line at 6.283185307179586, below exact τ and so outside the strip, not seam-started: cut rod 6v3 (two legs) and lune 2v1. Nothing is read twice there.

Every one of these legs passes all the same (all N1 verdicts green).

Caveats:
- A CRSEAMA print names only the first line holding an end, so there may be more lines in a strip than listed, never fewer.
- Prints are attached to the next verdict line. Where a test prints its labels before running, this lands on "(trailing)", so a few faces show no body name.

On B: I'm building oneround/corner-readings-land off oneround/corner-readings with your spec, no env gates. Sha follows.
