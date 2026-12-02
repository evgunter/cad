# EMBEDCORNER — drum-rounding (implementer brief)

Branch `embedcorner/drum-rounding`. Common terms:
`briefs/trace-then-fix-common.md` (binding). Review tier: single FULL
review, re-assessed when the trace names the fix.

Unit: `work/embedcorner/a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth.md`
(P0, M). One witness: the radius-0.7 drum whose half-circles are drawn
by hand (its pin passes, refusing). The two re-measures disagree on the
exit and neither traced it: on main, `Budget(Depth)` raised by the
walk's distance split (`Bound::pair`, `clearance.rs`) between the disc
`1v3` and the half-annulus `2v1`, whose cells sit either side of
`u = −0.35` with no near shared cell in their locals; on stuck-typing's
tree, the half-annulus `Local` just outside the half-circle at a site
that is neither `beside_curve`'s last arm nor `unread` (`graph_read`
uninstrumented). Settle which, and why the half-annulus's cell beside
the half-circle is read by nothing; the row's body has the history.

`clearance.rs` is EMBEDWALK's ground: if the fix belongs in the walk
rather than in a presentation, say so in your report before building it
there, with the trace, and the orchestrator settles where it goes.

The other trace-then-fix lane is `embedcorner/tangent-pair`.
