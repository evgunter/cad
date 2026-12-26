---
id: a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre
kind: unit
title: a plane's or line's origin and a cylinder's axis point are anchored at the carrier's point nearest the session box's centre
status: open
opened: 2026-12-19
priority: P1
cost: M
design: true
---


From the reach-lengths design fork on `[ev]` PR 9580 (both designers agree after three rounds; `analysis/design-fork/oneround-reach-lengths` @ `a87a18e38ff`, `round-3/`).

**The class it lifts (N2).** PR 9580 asks every length a carrier stores against the run's rounding reach `R = D·(K−1)·ε/ADMISSION_FLOOR` (about 2.53e6 m at 1e-9, 3.47e3 m at the least ε) and refuses past it. A plane's or line's origin, and a cylinder's frame origin (`StoredLength::AxisPoint`), is a gauge choice: any point of the carrier serves. A file can name one far off. Topo's tier-3 slab rows (planes anchored 5.3 km out) refuse at the least ε, pinned to the refusal by PR 9580; this unit turns them back.

**The state.** The carrier's constructor stores the origin (or axis point) at the carrier's point nearest the session box's centre. It is computed correctly rounded (error-free, or at `Interval` and refused if wider than ε), so the carrier does not move by u·L. Any carrier that meets the box then stores a point within D/2 of the centre, and passes the reach by construction.
- **Why the box's centre and not a point of the piece** (designers, round 3): the anchor is a function of the carrier alone, so it lives in the constructor. No mint site needs to supply a piece. Equal carriers store equal bits, which `topo::chart_region::declared_chart` (`surface_bits_equal`), `clearance::one_sphere_value`, `edge_wedge`, `splitting::finish` and `census` rely on.
- **The cost of the box's centre:** a small piece near a box corner reads through a lever of up to about 1,732 m. Measured at the least ε, that is 0.17ε true error and 0.66ε worst enclosure (`round-3/{A,B}.md`), inside the floor by construction. `[geom-brep.face-anchored.datum]`'s read-time slide stays.
- Moving the origin shifts the (u, v) or t parameter, so pcurves are minted after it.

**Not checked:** whether any caller relies on `frame.origin()` being the point it passed (a sketch's own origin). If one does, the sketch keeps its own datum beside the carrier.

Builds after PR 9580 lands.

**Order, 2026-12-24 (orchestrator).** P1, since the cone's storage unit waits on it. It follows the motion step: a moved carrier is stored by the same constructor, so what a move stores has to be settled first. It also meets `34c56038a6`, by which an imported line is stored where its surfaces alone fix it, so that an import is a fixed point: the anchor has to keep that.

**It meets a rule approved later, 2026-12-24 (orchestrator).** Ev approved on PR 9965, a day after PR 9580, that a rigid motion changes no parameter on a line (`crates/geom-core/README.md`, "A stored direction"). A point chosen from the carrier alone, in its constructor, moves along the line at every move, and with it whatever the chart stores. So where a carrier is held is with three designers again, together with the cone's storage, which has to go to Ev too: `briefs/where-a-carrier-is-held.md` on `oneround/briefs`.

**It changes shipped answers, 2026-12-26 (TOPO orchestrator).** `PlaneDistance` selections and the public `face_frame` and `edge_frame` read a carrier's stored origin as a point of the face or edge. Anchoring at the point nearest the box's centre puts it off the face, and changes it when the part moves. So those readers should be cured first: `work/refs/plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point.md` and `work/refs/face-frame-and-edge-frame-hand-out-an-origin-and-directions-that-the-kernel-picked.md`. Whether to park on them is yours.
