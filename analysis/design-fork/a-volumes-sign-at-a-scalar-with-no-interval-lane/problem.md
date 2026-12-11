You are a designer under `docs/prompts/designer.md` (read it in full
first). This is the statement of a problem, not of its answers: the
options are yours to find.

Practical: you are read-only on the repository. Read the tree as
`origin/main` holds it (`git -C /home/user/cad show origin/main:<path>`,
`git -C /home/user/cad grep <pattern> origin/main -- <paths>`); do not
check out, commit or push anything in `/home/user/cad`, and do not read
any branch named `analysis/*` or `oneround/reposing-census`. If you need
to run something, make a detached worktree of your own under
`~/.local/share/cad-work/` at a path named for this task with a random
suffix, use a `CARGO_TARGET_DIR` of your own outside it, and remove both
when you finish. Keep scratch files out of the shared session
scratchpad. Your final message is your report, in the two sections
`docs/prompts/designer.md` §5 names, at most 150 lines; do not name
yourself, your model or any other agent in it.

## The principle the question is read against

`crates/geom-core/README.md`, "Float rounding", and `docs/DESIGN.md`
`[simple.conditioned]`. Ev's ruling (PR 6329, and again on PR 8299 on
2026-12-05, in Ev's own words "yes, i want to keep this principle" and
"with re-posing is good"): a well conditioned computation is exact at
`f64`, and nothing charges, pads or estimates its rounding; a charge
that exists because a formula is ill conditioned goes with that
formula's re-posing. The sentence PR 8299 adds to the README (approved,
not yet merged): "A rounding bound is not a value a site holds: at `f64`
nothing reads, combines or decides one. What must account for rounding
is evaluated at `Interval`, whose enclosure is the bound."

The kernel's contract beside it: every point of the stored
representation is within ε of the real shape; a decision that cannot be
made soundly is refused or escalated, loudly, never guessed.

# A volume's sign at a scalar with no interval lane

## What needs deciding

A body's shells are told solid from void, and a body right way out
from inside out, by the sign of a signed volume. DESIGN's rule (D10,
as `topo::props::certify_role`'s doc states it): the volume's sign is
certified by its enclosure alone, never held against the band.
`certify_role` (`crates/topo/src/props.rs`) reads that sign two ways:

- **With a lane**: the walk's faces are re-derived in interval
  arithmetic and the enclosure's sign is the role; an enclosure that
  holds zero is `Open` or `Unresolved`, never a guess.
- **With none** ("a scalar with no interval lane, or a structural
  door"; `AtRestPolicy::quad_lane()` is `NoLane` at `Dual` today): the
  walk's own `f64`-like sums are read as the enclosure `[V − b, V + b]`
  with `b = rounding_bound(...)`:
  `ROUNDING_TERMS · u · Σ_f (n_f + 1) · R_f · D_f²` over the faces
  (`ROUNDING_TERMS = 16`). Its doc: "It is a stated bound, not a
  certificate: a scalar with no interval lane has none to give." A sum
  within `b` of zero is `SignLimit::Scalar`, "a capability limit".

Under the principle above, `b` is a rounding bound held at a
non-`Interval` scalar, combined and decided on; and "what must account
for rounding is evaluated at `Interval`" has nowhere to run at a scalar
with no such lane. **What does a volume-sign read do at a scalar that
has no interval lane, and at the structural doors that pass none, so
that every role it reports is right, what it cannot read is refused
with its true reason, and nothing holds a rounding bound?**

## Why it is a question now

The track that removes every `f64` rounding charge has this site
(`rounding_bound`, `certify_role`'s `lane_free`). The history is in
`work/tally/lane-free-volume-sign-reads-decide-on-a-rounded-sum.md`
(closed by PR 5119): before it, the lane-free reads decided on the bare
rounded sum, and a witness body (`far_anchored_slab` at 5 km, a slab of
+1e-13 m³ whose sum read −1.2e-12 m³) read the wrong sign; the stated
bound was the fix.

## Where to look

`crates/topo/src/props.rs`: `certify_role` and its doc whole,
`rounding_bound` and `ROUNDING_TERMS`, `read_sign`, `SignLimit`,
`Certified`, the caller that passes `rounding_bound` and every caller
that passes no lane (`validate::shell_role(…, None)`, the
`_structural` validators, `classify_shells_structural`, the census's
gate-shell filter); `AtRestPolicy::quad_lane`, `NoLane`, `QuadLaneOf`,
and why a dual has no lane (what a `Dual` body is for, and whether its
value part could be read at `Interval`); what each lane-free reader
does with `Unresolved(_, SignLimit::Scalar)` and with a wrong role;
the tier-3 tests around `far_anchored_slab`; `docs/DESIGN.md` D10 and
`[unrepresentable]`; how a face's closed form is anchored
(`face_anchored`, `shell_reference`), since the sum's conditioning is
set there.
