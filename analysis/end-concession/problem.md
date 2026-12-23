# Problem: how far may the end of a closing crease concede?

## What needs deciding
The kernel decides whether an edge is a crease (its two faces meet at an angle) or a tangency from one quantity, the *margin*: the sine of the angle between the faces, times a lever arm. It is a tangency where the margin is within the tolerance band, and a crease where it is past it.

C7 (`crates/geom-brep/README.md`) has an *end rule*. Where the margin reaches the band at an end of the edge, that end is "read one order down": the value there is conceded at the band "as a distance within ε of the vertex", and the first nonzero order decides, with the crease's sign. Ev ratified this as question 4 of PR 9374, and extended it on 2026-12-23 to an end where the arm closes instead of the sine (a cone's ruling at its apex, PR 9695, question 1). Read both PRs' bodies and comments.

The rule says nothing about how LONG the conceded stretch may be. Where the margin grows slowly from the end, the stretch beside the vertex on which the margin is inside the band can be far longer than ε. On that stretch the pointwise reading (`dihedral.rs`, D1, `[tolerance.epsilon]` in `docs/DESIGN.md`) says Smooth, while the whole-edge reader says the edge is a crease.

Decide what the rule should be: whether, and how, the concession is bounded, and what the edge is when it is not conceded.

## Measured cases
- Cone of half-angle 0.5 rad, apex at the origin, plane turned by θ about a ruling, reach 1, band zero 1e-9 and escalate 1e-8.
  - θ = 1e-7 over (0, 1): a crease. D1 reads Smooth over about the first 2.1 cm from the apex (PR 9695, review A).
  - θ = 1e-3 over (0, 1): a crease. D1 reads Smooth at t = 1e-6.
  - θ = 3.3e-7 over (1e-3, 1): PR 9695 now reads this as mixed or unread, not a crease, because that end is not the apex.
- The end rule's first example: a mitre where a fillet between two equal cylinders meets a corner. The sine goes to zero at the corner vertex (PR 9374, question 4).
These numbers come from earlier reports. Re-measure any your argument turns on.

## Constraints
- The kernel is greenfield and nothing is deployed, so churn is no argument either way.
- One reader decides an edge's class and every consumer consults it (PR 9374, question 1).
- An edge no means can read is to be refused at rest (PR 9374, question 2). That is not on main yet: see `work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`. So "leave it unread" will become a refusal.
- An ordinary crease into an apex or a mitre corner must stay a crease. For any bound you propose, say what it does to a 90° edge at an apex and to the mitre.

## Where to look
- `work/embedsmooth/a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps.md`, the row.
- C7 and C2 in `crates/geom-brep/README.md`; `[tolerance.epsilon]` in `docs/DESIGN.md`; `[topology.tiers]` in `crates/topo/README.md`, for the order-of-contact reading this rule borrows and how it bounds its own concession, if it does.
- `crates/geom-brep/src/contact.rs` (`end_read`, `end_read_factor`, `decide_cover`), `edge_wedge.rs` (`cone_ruling_rows`), `dihedral.rs`.
- Earlier fork reports: `/root/.local/share/cad-work/cone-fork/report-A.md` and `report-B.md`.

## Builds
You may run probes. Use your own git worktree of origin/main under `/root/.local/share/cad-work/end-fork/<A or B>/`, your own CARGO_TARGET_DIR beside it, and CARGO_INCREMENTAL=0. Run a short build or a targeted test as `local-scripts/with-build-slot.sh --express 600 -- <command>`. Delete the worktree and target dir when done. Commit, push and post nothing.
