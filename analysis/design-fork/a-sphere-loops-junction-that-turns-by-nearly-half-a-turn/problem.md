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

# A loop on a sphere whose junction turns by nearly half a turn

## What needs deciding

`geom_brep::props::curved::sphere_loop`
(`crates/geom-brep/src/props/curved.rs`) reads a loop of circular arcs
on a sphere: each arc's geodesic curvature, and at each junction the
signed turn between the arriving and departing tangents
(`atan2(n·(a × d), a·d)`). Where the two tangents are antiparallel the
turn is ±π and no signed angle decides which. The function takes a
`Cusp` that says how a junction near that pose is treated:

- `Cusp::Band` (`require_cusp_free`): the chord `|d + a|`, levered at
  the sphere's radius, is decided at the run's band, and a junction in
  the band refuses (`props_sphere_loop_cusp`). The mass-properties
  reader uses this.
- `Cusp::Rounding` (`require_turn_read`): the same chord is held
  against `geom_core::rounding_charge(|d| + |a|)` alone, with
  `Band::enclosure_sign()`. Its one reader is `sphere_pole_left`,
  which `chart_singularity.rs` calls to say which side of a sphere
  face's loops a pole of the sphere's chart lies on. The doc's reason:
  "a lens a band wide turns by nearly half a turn at each tip, and the
  side its loop leaves a pole on is still its turning's", so the
  junction is read "as the corner it is, against the tangents'
  rounding rather than the band".

The same function reads each arc's circulation about the pole "off the
pole's height over the arc's carrier plane as an exact order against
that height's rounding (`chart_singularity_pole_plane`), not against a
band".

Under the principle above, both are `f64` values holding a rounding
charge and deciding on it. **What does `sphere_pole_left` read at a
junction whose tangents are nearly antiparallel, and at a pole whose
height over an arc's plane is nearly zero, decided against what, so
that the side of its loops a sphere face lies on is right (or loudly
unread) for a lens narrower than the band, and nothing holds a
rounding charge?**

## Why it is a question now

The track that removes every `f64` rounding charge has these two
sites. Its seed said "decide the cusp at the band"; the code's own
doc says why that would refuse a band-wide lens that should read. The
census could not say which gives.

## Where to look

`crates/geom-brep/src/props/curved.rs`: `sphere_loop`, `Cusp`,
`require_turn_read`, `require_cusp_free`, `sphere_pole_left` and its
doc whole, `pole_turning`, the `chart_singularity_pole_plane`
decision and `PoleLeft`; `crates/geom-brep/src/chart_singularity.rs`:
the caller, what it does with `PoleLeft::NoClosedForm` and with an
unread loop, and what the answer feeds (which faces, which verbs);
what a "lens a band wide" is as a body (two arcs on a sphere meeting
at two tips; who builds one: a Boolean's sliver, a trimmed sphere
face) and what the kernel's contract says of a face narrower than the
band; how the turning's total is checked ("a whole turn up to
rounding, read against half a turn"); the tests that pin the two
readings (`git grep chart_singularity_cusp`, `chart_singularity_pole_plane`,
`sphere_pole_left` under `crates/`); `Band::enclosure_sign`; the
`Interval` lane's reading of the same loop.
