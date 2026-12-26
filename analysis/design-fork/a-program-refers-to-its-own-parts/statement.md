# The problem, as given to every designer

**Setting.** A profile (a 2-D outline) is stored as a program: a list of loops, each a list of steps, each step drawing one or more pieces. A loop, and soon a run of steps inside a loop, can stand in a block `each k { ... }` that is drawn once for each value of an index `k`. Ev ruled that part of a profile may refer to an earlier part of the same profile, through 2-D pose variables in the profile's own coordinates: a variable of kind `Point2` or `Direction2` may be defined by a read of a piece that an earlier step drew.

**What needs deciding.** What a stored document holds, and what it means, when part of a program refers to a part that the program cannot name by a fixed address:

1. **The loop's own entry.** `Start` is the entry's point and direction. As a target it also closes the loop. Ev wrote on 2026-12-08 that `Start` "should become one reference within [this scheme], read like any other earlier part, and not stay a separate token beside it".
2. **The next copy's entry.** `Next`, in a ring (a loop that is only copies of a run), is the following copy's entry, and `Start` at the last copy. Ev said that the same goes for `Next`.
3. **A piece of the copy being drawn.** Inside a block, a step may want the centre or start of a piece that an earlier step of the same copy drew. The locator of a piece today is a step, a role, and a list of fixed member numbers.

**Why now.** The units that build these reads are being cut, and the units that build runs and rings follow them. The stored form is what the Python surface and the profile editor will show.

**It may be one question or several.** Say which.

**Where to look.** `docs/PATHS-DESIGN.md`, §1b, §2 (*The state*, *Closure*, *Composition*) and §4. Its §1b was shortened by PR 9932 with no decision changed; the ratified longer text is at `git show 91c30c8bf1^1:docs/PATHS-DESIGN.md`. `docs/DESIGN.md`, `[variables]` and `[repetition]`. `crates/editor-core/VARIABLES.md`. `crates/editor-core/src/names/README.md`. `crates/editor-core/src/pose2.rs`, `program.rs`, `repetition.rs`. In `work/`: `selfref/a-profile-cannot-refer-to-its-own-earlier-parts.md` (the rulings; its last section is Ev's note on `Start`), `selfref/log.md`, `repeat/plan.md`, `repeat/a-ring-closes-each-k-from-its-start-point.md`, `repeat/a-chain-repeats-a-run-of-its-steps-with-each.md`, `repeat/a-loop-cannot-repeat-inside-a-profile.md` and `repeat/the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to.md`. Ev's words are on PRs 6289, 6346, 8561 and 8631 (read the comments too: `gh api repos/evgunter/cad/issues/<n>/comments`).

Take as built: every point argument of a step holds one `Point2` variable, which a person may name to share it (in progress on `selfref/point2-argument`), and there is one fillet verb (in progress, PR 11378).
