---
id: revolve-carriers-state-only-the-rim
kind: issue
title: the revolve latitude carriers register the rim identity but cannot state the span one: the builder is never handed the far endpoint
status: deferred
opened: 2026-09-06
priority: P3
cost: H
---


**Opened by M10-9's fix pass** (R2 MINOR-5: spec §2 amendment A1's
"the unit of scope is the CONSTRUCTOR" was applied to one constructor
of two).

Two more builders mint a `Curve3::Circle` from a point and a centre
under the same guarantee as the swept arc carrier's:

- `crates/sweep/src/revolve/surfaces.rs`, `revolved_strut_spec` — the
  latitude strut/rim, `center = frame.foot3(point)`, `radius` the
  sketch point's radial extent from the same axis;
- `crates/sweep/src/revolve/full.rs`, the band-2 rim spec — the same
  shape at `cls.verts[..].r`.

**The rim identity IS stated there now** (`‖q − center‖ = radius`,
through `swept::register_rim_identity`, whose doc comment carries the
argument): the centre is the foot of the perpendicular from the sketch
point to the axis, the radius is that point's radial extent from the
same axis, and both are placed by one rigid `frame.place`. Both files
are on `scripts/gates/register-equal-allowlist.sh`.

**The SPAN identity is not, and cannot be, at these sites.** The
carrier's far endpoint is `carrier.eval(param_end)`, and the
registration has to be made against the vertex the topology will pin it
to — `q_to`. `revolved_strut_spec` is handed `point`, `radius`, `q`
(the START point), the frame, `theta` and the carrier axis, and
`full.rs`'s band-2 spec is handed `qpi[i]` and `half`; neither is given
the far vertex, which the caller mints separately. Stating the identity
would mean either passing `q_to` down (a signature change through the
revolve pipeline) or re-deriving it in the builder (a second expression
for the same point, which is exactly the same-object condition
failing).

## What is owed

- A decision on whether the revolve pipeline should hand its carrier
  builders both endpoints, as `sweep::swept::placed_segment_spec`
  already does. It is a signature change, not a tier change, and it
  would make the span identity stateable at three constructors instead
  of one.
- The measurement that would justify it: no M10 driver document is
  bounded by a revolve carrier's endpoint pinning today
  (`m10_5_r1_probes_interval`'s quarter-revolve is the only revolve
  fixture in the driver's suites, and it is not one of the four
  documents whose ceilings M10-9 measures). Until one is, this is
  machinery for zero certificate content (ERROR-DESIGN E6) and the row
  stays filed rather than built.

## Re-homed at M10's exit sweep (2026-09-13)

Here because the two builders are `crates/sweep/src/revolve/surfaces.rs` and
`revolve/full.rs`, this program's paths, and what is owed is a constructor change:
the builder is never handed the far endpoint the span identity would be stated
about. The door the registration goes through is SYM's and is named in the body.

From `work/m10/` at M10's close (`docs/DOC-LEDGER.md` sweep 13; the walk and the directory are recoverable at the SHA it names). The id is unchanged.

## Deferred (2026-10-02)

Not-now under ERROR-DESIGN E6, the ratified rule against machinery for
zero certificate content. As "What is owed" above says, no measured
document is bounded by a revolve carrier's endpoint pinning. The row
opens again when one is, for example when an M10 driver document or a
PROPS study revolves a profile whose ceiling a revolve carrier sets.


- 2026-11-14 — **The rim identity is no longer registered** (BOXFINISH `boxfinish/sweep-frames`). The latitude carriers take their `u_ref` from the revolve's frame (`u₃`, turned to the far station), not from `(q − center).normalize()`, so a latitude through its point is `center + r·u₃ = q`, which the plain form proves; `swept::register_rim_identity` and its three call sites are deleted, and `revolve_washer::m10_9_the_revolve_carriers_state_their_rim_identity` went with them (measured: door open and door shut read 497/457 on the washer). The span identity this row defers is unchanged in kind: the far end is `carrier.eval(param_end)`, still never handed the far vertex.

**2026-12-24 (tracker clean-up):** The rim half is moot: `register_rim_identity` is deleted. The span half stands as deferred: no measured document is bounded by it. P3, from P1: the row itself says building it would buy no certificate.
