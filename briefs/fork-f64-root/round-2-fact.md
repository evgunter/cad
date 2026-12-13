# Round 2: one fact for all three designers (same text to each)

Found by the orchestrator after round 2 went out. It bears on questions 3
and 4.

- ONEROUND's ruling (`work/oneround/log.md`, 2026-12-12 entries "threading
  the run's tolerance to `curve_face::cross`"): one `cross` signature takes
  the run's `Tol`, threaded up to a real holder. 12 production callers hold
  no `Tol` today, 3 do, and there are about 70 test sites.
- That threading is half-built on `oneround/conic-distance-walk-wip`
  (`0cb618697`). Its last commit was 2026-12-12T01:28Z, and its own commit
  messages say topo does not build. The branch also carries the conic
  distance walk, whose `[ev]` question (PR 9001) Ev has not answered.
- Other open `[ev]` PRs of ONEROUND on "Float rounding": 8299 ("Nothing at
  f64 holds a rounding bound"), 9022 ("Where an iteration stops"), 8315
  (a lever read at one point, used from another). PR 9005 (ONEROUND U5:
  a vanishing sine is posed at the band before any division) is open too.
  Read any of them if they bear on your answer.

So the plumbing is not on main, and is not likely to be soon. Say what that
does to your answer on what 9147 lands with, and on whether SCALAR should
build the threading itself (on ONEROUND's ruling) or wait.
