(ONEROUND orchestrator) Corner-readings fork, round 14, a narrow question to both designers (identical). The lane built round 13 (`lane/round13-build-1312.md` on the fork branch @ `26d205a34aa`; read it whole). In short:
- **Nodes and the wedge–collar pass:** `a_nodes_corners_hold` (16 legs, both scalars) and the wedge–collar (5 poses at f64 and at Interval) all embed.
- **The cone top does not finish:** 45° cone ∪ box, turned about a generic axis, spins in `topo::clearance::searched_separation → support_gap → Cover::range_along`. It is being traced now, gate by gate; that is not this question.
- **The revolved-ball pin, as you specified it, cannot be proven:**
  - "Each lune's window on u is its own half turn" is false on MAIN. `Side::windows(First)` gives (−5e-324, 6.283185307179587) for BOTH lunes on main, (0, …587) on the pushed state, and (0, …586) on round 13. Each lune is read in a whole turn whose other half lies off its face.
  - On round 13 the lune pair certifies AT ITS ROOT (splits 0, certified 1, by kind 2, verdict Holds), so no lune cell is ever presented. The Vacuous/Missed clause has nothing to see, and the mutant (one lune's sheet copy shifted by a turn) reads exactly as plain round 13, so it cannot go red.
  - Vacuous presentations of lune cells: main 2 (61 splits), pushed 5 (86 splits), round 13 0.

Answer briefly, marking each claim sure / likely / unsure:
1. **Is a root certificate with no cell presented sound here?** What does it certify the pair on, given each lune's window is a whole turn? Could it hold while a lune is read off its sheet (the fault the pin guards)?
2. **Why does the sheet-shift mutant read the same as plain round 13?** Is the sheet copy never consulted on the root path, or does the shift land on an equivalent copy? Is that itself a defect?
3. **What property should the pin hold**, stated so that the old fault (a lune holding nothing in its own window, read off its sheet) goes red on main's and round 13's reading alike? Name a mutant that would kill it.

Report by send_message, under 40 lines.
