---
id: the-cone-pairs-region-reading-keeps-parallel-spellings
kind: issue
title: The cone pairs' region reading keeps parallel spellings: ball-only wrappers beside the cover readers, two exits, an index protocol and a magic window reading
status: open
opened: 2027-01-01
priority: P3
cost: E
---


Filed by the cone-pairs-own-region unit (`sectcone/cone-pairs-own-region`, PR 12227) in its review fix pass: both reviews' style notes, gathered here as the fix pass left them.

## What

- **Wrapper pairs.** Beside each reader that takes the region as a cover stands a ball-only wrapper that delegates: `ConeRuledPose::decide`/`decide_over`, `decide_sphere`/`decide_sphere_over`, `intersect::cone_cylinder_section`/`_over`, `ruling::coverage`/`coverage_within`, `coverage_of_either`/`_within`. The old names are called by tests and by `ssi::cone_ruled_ssi` (a test vehicle).
- **Three types for one idea.** `cones::Over`, `topo`'s `section_table::Over` and `geom_brep::Reach` each hold "a ball, or a cover with its ball"; two share a name.
- **Two exits.** `ssi::march::WindowExit` is `BallExit` without its ball; the two sphere arms in `march_cone_ruled` differ only in the exit.
- **An index protocol.** `ruling::Sweeper::bounds` returns `[Option<Iv>; 3]` whose slot 0 is always `Some`, with an `unreachable!` and a match on the index.
- **A magic reading.** `ruling::Window::past_point` answers `−1` for a window with no end, which `Over::window` never builds; the invariant is held by convention.
- **Two stance rules.** `plane_cone`'s `holds` reads a cover's nearest from the apex in space, and the cone pairs' `Over::excludes_apex` reads the cover's window along the axis, the measure their sweep is cut by (PR 12227's fix pass; plane × cone lists closed-form spans cut by the cover's ranges along the line and the axis, and refuses a span across an apex it does not hold, so the nearest reading does not list a point its spans cross). One home for the rule each pair reads on its own measure would keep the two from drifting.
- **A reused message.** `march_cone_ruled`'s `(ConeStance::Clear, ..) => WrongLane` refuses with the lane's message about touching poses.

None changes an answer. P3, E.

## Done when

The ball-only wrappers are gone (their callers hand `Reach::Ball`), one type holds a region as ball-or-cover, the two exits are one, `Sweeper::bounds` names its slots, a window with no end cannot be built, and `Clear`'s refusal names itself; the cone pairs' and plane × cone's stance rules say in one place which measure each reads.
