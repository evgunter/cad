corner-readings, round 13 (briefs/corner-r13-lane.md). STOPPED at stage 1: the cone top does not finish. Run locally on 86914329a in my probe worktree, with CORNER_MODE=encl SLACK2=1 CR_SEAMSTART CR_INNER plus the new gates CR_SEAM2 and CR_NEAR. Nothing is pushed and nothing is running.

BUILD
1. CR_SEAM2: a whole-turn window starts only at an edge the face uses twice on the axis, at its .hi(), via turn_from (which CR_INNER gives the inner end). With no such edge it is full_turn() = (0, turns(1).lo()).
2. CR_INNER is unchanged.
3. CR_NEAR, for unposed lines (the presentation's `posed` flag, threaded to line_on_side):
   - line_on_side = within_touch(line, side, outward, (0, ∞)): every value at the side or beyond it;
   - past = within_touch(line, far, out, (0, ∞)): the min.
   - Posed lines keep the encl reading.
4. The revolved-ball pin is restated as specified. I added a probe count of Vacuous presentations, since the receipt has no field for Missed or Vacuous; "outside" is in the receipt. The mutant (CR_MUT_LUNE=<face>) shifts that lune's sheet copy by a turn in `sheets`.

STAGE 1
- a_nodes_corners_hold, every leg (16), both scalars: PASS (476 s).
- Wedge–collar, 5 poses × f64/Interval: PASS, all 10 embedded.
- CONE TOP: DOES NOT FINISH. 45° cone ∪ box as built embeds. The next leg, 45° cone ∪ box turned about a generic axis, ran over 7 min directly without finishing. The nextest run of the test went to 55 min of CPU before I killed it; the pushed state does all 30 legs in about 12 s.
  - gdb on the stuck walk: topo::clearance::searched_separation → apart_by_support → support_gap → Cover::range_along, folding supports. It is busy, not deadlocked: rayon idle, one thread at 100%.
  - Not yet traced: which pair it is on, or whether the 65536-pair budget is ever reached.

ZERO-WIDTH (Local) PRINTS: 39, all on the wedge's cylinder 1v11. They are INVERTED pieces, not line-wide strips:
- cell u = (4.71238898038469, 6.283185307179588), piece x = (6.283185307179586, 4.712388980384691), width −1.5708 (×15);
- the same at the …669/…606 widening (×15);
- cell u = (6.283185307179585, 7.853981633974489), piece x = (7.853981633974478, 6.283185307179588), width −1.5708 (×9).
- Each is a clip that moved one side to the line at the far end of the cell, so the piece is empty. No zero-width strip the width of a line appeared. The wedge passes regardless.

REVOLVED-BALL PIN, as specified: it can't be proven as written. It is red on MAIN itself, and its mutant cannot fire on round 13.
- Lune windows, from Side::windows(First):
  - main: (−5e-324, 6.283185307179587) for BOTH lunes;
  - pushed: (0, …587);
  - round 13: (0, …586).
  - So "each lune's window is its own half turn" is false on main. Each lune is read in a whole turn, and the other half is off its face.
- Vacuous presentations of lune cells: main 2 (61 splits), pushed 5 (86 splits), round 13 0.
  - On round 13 the lune pair CERTIFIES AT ITS ROOT: splits 0, certified 1, by kind 2, verdict Holds. No lune cell is ever presented.
  - So both mutants (1v3, 2v1) read exactly as plain round 13, and the pin would not go red. On the pushed state the mutant run did not finish within 300 s.
- So I could not show the restated pin red. The window clause needs re-specifying against main's whole-turn lune window. And a root certificate with no cell read leaves the Vacuous/Missed clause with nothing to see. Which property should the pin hold?

NOT RUN, per the stop rule: the ball guards, the rod, the pole, hosted, the eight bodies.

Next, if you want it: trace the stuck turned leg (the pair, the depth, and the pair count against its budget). Logs are ~/.local/share/cad-work/corner-readings/p13_*.log.
