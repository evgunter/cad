---
id: a-span-ends-in-band-run-is-read-only-on-the-composites-shallow-path
kind: issue
title: A span end's in-band run is read only on the ring composite's shallow path, so a steep crossing within ε ÷ sine of an end is not joined to it
status: open
opened: 2026-12-14
priority: P2
refs: [9181, the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14, the designers' closing rounds on `analysis/design-fork/scalar-searched-root-f64`).

DL5.2 (`crates/geom-core/README.md`, readers paragraph) now asks where a crossing's root stands against an end of the model, in a form the crossing's sine does not enter: today, whether the end's point lies within the band of the surface. Where it does, the root and the end are one meeting.

On main, the ring composite reads an end in two ways:
- **`near_end`** (`crates/geom-brep/src/curve_face/composite/walk.rs:1243`) reads the end's point against the band first. It absorbs a root only within about ε of arc.
- **Within ε ÷ sine.** A root within ε ÷ sine of an end is joined to it only on the shallow path, as `Closing::Joined` (`walk.rs:902-904`, chosen beside `Closing::Band` at `:906`), with the end rule's run (`crates/geom-brep/src/curve_pair/span.rs`, `Span::place_root` at `:849`).

So a steep crossing whose root lies between ε and ε ÷ sine of an end that reads ON is not joined to the end. Today the PR 9147 pose decides by the root's place, and under the ruling the end's own point decides.

**Owed.**
- Read the end rule's run on the steep path too, so an end that reads ON absorbs a crossing in its in-band run.
- This is one of the three re-posings that `the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires` waits on.
