# Design question: a section that crosses a cover box exactly on one of its edges

## What fails
A plane tilted exactly 45° to a torus's axis refuses every boolean op at every ε
(row `work/secttorus/a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three.md`, P0).
44.9° and 45.1° build. The payload is
`GermSectionUnbuilt { Torus × Plane, why: Carry(March(TubeNotOneArc { rungs: 16, cause: Undecided(Indeterminate { MarginDiag(Invalid), band 1e-9..1e-8, "ssi_tube_one_arc" }) })) }`,
raised in `geom_brep::ssi::certify`'s `limb_three` (`Shortfall::Undecided` arm).

## What an implementer measured (treat as findings to check, not as settled)
- The `MarginDiag(Invalid)` is not a measurement: the `Undecided` arm builds it from `Margin::of(NaN)` on purpose. No NaN, empty interval or zero divisor occurs.
- On all 16 rungs (donut R 2, r 0.5; plane x + y = 0.1, normal (1,1,0)/√2 up to the frame), each rung whose clearance holds gets `one_arc = Some(Err(Undecided))`. In every case `one_arc_r3` stops at `face_roots(..) == None` on one box of ~1168; inside it, `face_walk` on the box face held at x hits `EXIT_DEPTH` with 4036 of 4096 pieces unspent. At the stalled piece the plane encloses [-5.4e-9, 9.8e-8], the torus [-4.1e-8, 8e-17], the Krawczyk Jacobian is regular (det ≈ 0.49), the piece is 5.8e-8 × 9e-8.
- At all 16 stalls the face's fixed x plus the piece's y-low equals the plane's constant to rounding (residual −8e-17 / −3e-17): the plane contains the box edge (x_hi, y_lo, ·). The section crosses the box boundary transversally, exactly on that edge, and the walk can show neither "inside" nor "misses" there. The one-arc module's docs give edge and corner rules only for tangential touches.
- Why the edge lies on the plane: link boxes are hulls of carrier spans grown by the same radius on every axis (`Box3::pad`, `ssi/enclose.rs`). For a carrier lying in a plane with normal (a, b, 0), the hull's (x_max, y_min) edge lies on that plane (the same control point); growing by r on every axis moves it off by (|a| − |b|)·r, which is zero exactly when |a| = |b|.
- Class checks (donut, union, through (0, .1, 0)): normal (0, .707, −.707) refuses the same way; (.612, .707, −.354) builds; (.612, .5, −.612) builds (a tie with no zero component); a plane through the axis takes a closed-form arm and never marches. A fat torus (1, 0.6) at 45° through the centre refuses all six ops, every stall on an edge lying on x + y = 0 to 3e-18. 44.99° … 44.99999° all build, volumes within ~1e-12 relative of quadrature (at 44.99999° the edge is ~1e-8 off the plane and the walk resolves it), so the failing class is the tie to rounding.
- A throwaway experiment that moved the edges off the plane made 45° union build at the default ε, volume 1733.0932555167865 against quadrature 1733.0932555156683: on this pose the edge tie is the only obstacle.
- Unmeasured, by argument: the chart lane (`boundary_zeros` over `chart_tube_windows`, grown by `speeds().pad`) and `ssi/four.rs`'s `face_walk` over `PairBoxes::pad` build their windows the same way (hull plus a pad), so a straight span whose slope matches the pad's ratio could put a window corner on the zero set, where the corner rule refuses. Other ℝ³-lane analytic pairs whose section lies in a plane with normal (±a, ±a, 0) up to axis order (e.g. a torus turned 45° about z cut by a coaxial sphere or cylinder) should show it too.

## What needs deciding
How the certified section's one-arc proof (and the cover it runs over) should treat a section that meets a cover box's boundary on an edge or a corner — including when the cover's own construction puts it there — so that this class builds, and at which layer the answer belongs. Whether the question is posed at the right level is yours to judge (designer.md §1).

## Related
- `work/ssiarith/the-pads-rung-costs-a-one-arc-proof-over-boxes-the-arc-leaves-at-their-corners.md` (P2, open, unmeasured there) reads the same structural fact (span ends at hull corners, the arc leaves near box edges) as the likely cost of the narrow rung.
- Ground: `crates/geom-brep/src/ssi*` is SSIARITH's, SSIEDGE's and SSIMARCH's (all `ready`, nobody working them now). SECTCONE's live branch `origin/sectcone/plane-torus-on-the-value` moves plane × torus onto the carried lane; by reading, that march still certifies through `limb_three` and `one_arc_r3`.
- Repro probe (uncommitted, not on any branch): `/root/.local/share/cad-work/secttorus-c5-survey/cad/crates/sweep/tests/survey/c5.rs`; scratch outputs `~/.local/share/cad-work/secttorus-c5-survey/scratch/tilt45-*.txt`.
