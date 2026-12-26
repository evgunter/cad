# Which corner the old verbs round, measured against the first crossing

By the lane of PR 11378 at fcd47c83dae, 2026-12-26, with a temporary probe.
Full text: that session's message of 09:55:31 UTC
(session_018u3gVKZEfrY3i1LR2aWPSx). Not rerun by the orchestrator.

"First" is the first crossing that the incoming side meets going forward
from its last written point.

Random corners (360,000): both-crossing cases that the old verbs draw round
the first corner in 41,902 and another in 5,055. Of the 5,055 the first also
fits in 3,731 (passed over for the half-turn cap on the arrival arc 2,438,
the ladder 1,177, the pose's point 116) and does not in 1,324.

Written programs that round a corner other than the first today:
- tour rocker and the Python north star, arc into line. Boss: circle (7,0)
  r1.5 from (8.5,0), line through (4.05,1.35), r .5: first (8.065,1.056),
  rounded (6.1,1.2); the first fits. Hub: circle (0,0) r2.5 from (-2.5,0),
  line through (3,-1.75): first (-2.471,-.382), rounded (2,-1.5); the first
  does not fit.
- GUIDE.md's `arc_fillet(End ..)` example, Rust and Python: circle (2,1) r1,
  own end (3,1), y=1.5 west to (0,1.5), r .1: first (2.866,1.5), rounded
  (1.134,1.5); the first fits. GUIDE's `Center` example rounds the first.
- line into arc: `path_property` radius_and_via_arrivals..., y=0 east from
  (0,0), circle (2,.5) r1 to (2,1.5), r .25: (1.134,0), rounded (2.866,0).
  `arc_onto` tests and test_paths via arrivals: (1.414,.586), rounded
  (-1.414,3.414).
- arc into arc: test_a_directed_tip_rounds_the_circle_tangent_to_it, first
  (.978,.793), rounded (.422,1.907), by the ladder. Enclosing-fillet probes.
- the eye (vesica): the incoming point is itself a crossing (sweep 0), and
  the other is rounded. Counted as (0, 2pi) it is the first.

Of the 6,723 that only `along` as built draws: 2,135 are line into line;
of the rest 4,159 round the first corner and 429 the other.

By reading: a guided replay records the winner's index and takes it, never
re-running the ladder. `Arc::via`'s `q` is not held to come after the corner.
