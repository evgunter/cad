# What the admission floor covers

Read `docs/prompts/designer.md` in full first; it binds you. This file states a problem, not solutions: the options are yours to find. Every fact below was read on `origin/main` unless it is marked as someone's figure; a marked figure is that agent's claim, and you may re-take it.

## What the text says

- DESIGN `[simple.conditioned]` (`docs/DESIGN.md`, "Well-conditioned, then exact"): "Every computation is posed so that it is well-conditioned where its result is decided, and at `f64` its values are then treated as real numbers: nothing charges, pads or estimates float rounding, because handling rounding everywhere is complicated and the `Interval` lane exists for what must account for it. A quantity that can vanish is a pose decided before anything divides by it, and a formula or stored form that loses digits is re-posed or re-minted. The one statement about rounding is the run's admission check".
- `crates/geom-core/README.md`, "Float rounding", the run's admission rule: "The *admission floor* (`ADMISSION_FLOOR`, `SHORT_CHAIN_ULPS · u · box`) is the rounding of a short, division-free chain of operations on in-box coordinates: a fixed count of unit roundoffs times the session box. The *headroom* is `(K − 1)·ε` … A run is admitted only where ε is at least ε_min(K), the larger of the admission floor over K's headroom, `ADMISSION_FLOOR / (K − 1)`, and a coordinate's spacing at the box edge, `u · box`. … This is the one statement about rounding, and no site charges it."
- DESIGN `[verdicts]`: "K's headroom absorbs f64 rounding by the run's admission rule ([simple.conditioned]): a formula whose error is amplified by a vanishing quantity (a division by sin θ, |n|², a near-zero determinant) is a defect, re-posed, never covered by K."
- The constants (`crates/geom-core/src/running.rs`, `crates/geom-core/src/tolerance.rs`): `SHORT_CHAIN_ULPS = 16`, `UNIT_ROUNDOFF = 2⁻⁵³`, `SESSION_BOX_EXTENT = 1e3` m, so `ADMISSION_FLOOR` is about 1.78e-12 m; `DEFAULT_K = 10`, so the least admitted ε is about 1.97e-13 m, and there the headroom `(K − 1)·ε` equals the floor. The box bounds each coordinate by the extent, so two in-box points stand up to `2√3 · 1e3` m (about 3,464 m) apart; a radius is not bounded by the box where only a patch of its surface is inside.
- On main many decision sites still add a charge to what they read, `geom_core::running::rounding_charge(terms)` (`SHORT_CHAIN_ULPS` unit roundoffs of a term bound), through `decide_across_reported`. One of them, `crates/geom-brep/src/pair_section/torus.rs`, `sphere_gap`: the gap is formed from `ρ` and `h` (the sphere centre's distance from the torus axis and its height along it, themselves formed from the difference of two centres), two norms `√((ρ ∓ R)² + h²)` and two levels, and is decided across `rounding_charge(ring.size() + radius + ρ + |h|)`.

## What Ev has said

- The principle's text is Ev's (PR 6329). On PR 8299 (open; the sentences on branch `oneround/ev-no-rounding-bound`, `crates/geom-core/README.md`, "Float rounding": "A rounding bound is not a value a site holds: at `f64` nothing reads, combines or decides one. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound.") Ev answered, 2026-12-05: "1. yes, i want to keep this principle 2. with re-posing is good" (the second: a site's charge goes when its site is re-posed, not before).
- The program that follows from it is `work/oneround/site-rounding-charges-owed-a-re-posing.md` (the census of every site and its unit). Its unit U1 (PR 9010, branch `oneround/pads-deleted`) deleted the charge at the sites the census classed as already well conditioned.

## What was found

- **A demonstrated wrong answer.** PR 9010's review (report at `review/PR-9010/report.md` on branch `oneround/review-pads-deleted-fd9745ef`; its rows and 60-digit oracle also under `briefs/pads-deleted-probes/` on branch `oneround/briefs`) ran the PR's head at `CAD_TOLERANCE_EPS=2e-13`: a torus of radii 0.30 and 0.05 m near one corner of the box against a sphere centred at the opposite corner (radius 3,288.8 m, both centres and the touch point inside the box) reads "definitely not tangent" at an exact gap of 1.30e-13 m (inside ε) and "tangent" at an exact gap of 2.14e-12 m (past Kε). The reviewer measures the bare `f64` value off by 1.2 to 1.3 admission floors. Main, with its charge, escalates both poses. With ε at 1e-12 or more the reviewer found no wrong pose.
- **The same reviewer's samples at two sibling sites** stayed under the floor: `kc_sphere_tangency` at most 0.77 of it in 400,000 opposite-corner draws, `kt_apex_on_torus` at most 0.11.
- **The lane's table (its figures, first-order worst case, not checked by anyone else).** For each decision site whose charge U1 deleted, it counted each rounding times the magnitude it rounds at, with a box diagonal between two points and radii as given admitted. Ten of nineteen sites exceed the floor, by 1.24 to 2.8 times: the sphere-torus gap (2.4), the ruled cylinders' discriminant and its slope (1.5), a cone against a sphere (2.8), a cone's apex on a torus (2.4), the coaxial tube (2.0), a circle against a torus's meridian (2.2), `profile`'s segment clear of a circle (1.24), `solid_contain`'s torus root slack (at least 1.7), `reach_margin`'s incidence (1.3). Its account of the pattern: each failing chain starts from a difference of world coordinates (a centre less an apex or a foot, two axes' origins), then projects and takes a norm, 9 to 13 roundings at that difference's size, where the floor's sixteen unit roundoffs of the box cover about 4.6 roundings at the diagonal. The nine that fit have no world difference in the chain, or an error relative to a quantity already under the band. It also reports that main's own charge at most of these sites (sixteen unit roundoffs of a size near the diagonal, about 1.7 floors) is itself below its worst-case bound for them. The table is in the lane's message, copied below this file as `lane-table.md`.
- **Decided already, and not the question:** PR 9010 keeps main's charge, unchanged, at the ten sites and deletes only at the nine that fit. That is the state until what follows is settled.

## What needs deciding

What is the kernel's answer for a decision like these: one whose natural `f64` reading, on admitted input, can round by more than the admission floor?

That includes, at least: what the admission rule promises and to which readings (what "a short, division-free chain of operations on in-box coordinates" has to mean for the promise to be true, and how a site is known to be inside it or outside it); what a decision that is outside it does; and what follows for main as it stands (the charged sites), for the census's remaining units, and for the units of this program now in review or in a fix pass that deleted a charge on a conditioning argument (PRs 9005, 9006, 9008, 9015, 9016; each PR's body says what it deleted and why).

## Where to look

- `docs/DESIGN.md`: `[simple.conditioned]`, `[verdicts]`, `[tolerance.recourse]`; `crates/geom-core/README.md`, "Float rounding", whole.
- `crates/geom-core/src/tolerance.rs` (admission, `eps_min`, `rounding_reach`), `crates/geom-core/src/running.rs` (`SHORT_CHAIN_ULPS`, `rounding_charge`, and the guards that measure them).
- `crates/geom-brep/src/pair_section/` (`torus.rs`, `cones.rs`, `cone_torus.rs`, `ruling.rs`, `cylinders.rs`), `crates/topo/src/solid_contain.rs`, `crates/profile/src/seg.rs`: the sites, on main (charged) and on `oneround/pads-deleted` at `1ef47085bec4` (bare).
- `work/oneround/site-rounding-charges-owed-a-re-posing.md`; `work/oneround/log.md`, the entries of 2026-12-12.
- Open `[ev]` PRs that touch the same section, for context only (none is decided): PR 8299 (the principle's sentences), PR 9001 (a conic's walk; it proposes a sentence admitting a double-double read past a floor of its own), PR 9007, PR 9013.
- You may build and measure. Use a private `CARGO_TARGET_DIR` outside any worktree and wrap cargo in `local-scripts/with-build-slot.sh`; the reviewer's oracle and rows are liftable as they stand.

## The report

As `docs/prompts/designer.md` §5: `## For Ev` (forwarded unsigned; name no model and no lane) and `## For the orchestrator`; 150 lines at most.
