# `scripts/gates/` — the invariants CI holds that Rust cannot express

**Each file here is one gate, and the directory is the roster.**
`scripts/run-gates.sh` runs every `*.sh` here except `lib.sh`, and beside
them `scripts/payload-rung-sweep.py`, which is no gate file. The
`lint` job of `ci.yml` runs it, and the `gate-selftests` job of
`nightly.yml` runs it with `--selftest`, and fails a gate that does not
print its own `<gate> selftest OK`.

Every gate takes `--root DIR` and `--selftest`. `lib.sh` has what they
share: the Rust reader, the resolver of test-only modules, and the
self-test harness. What a gate's matcher can and cannot see is in that
gate's header.

## Why these rules are greps, and not lints or types

**What Rust can state is a type, and a gate holds only the rest.** Four
gates guard the disciplines that the design leans on most:

| Gate | The rule |
| --- | --- |
| `bounds-allowlist.sh` | where a compound `Bounds` bound may be named: at a site marked with its ruling |
| `evalscalar-allowlist.sh` | the same rule over the name `EvalScalar` |
| `no-extra-real-bounds.sh` | no second bound on a type parameter carrying `Real` |
| `interval-square-allowlist.sh` | no `x * x` where the enclosure may straddle zero |

For the first three, the types do most of the work: `Real` has no
comparison, `Bounds`, `Decide` and `SpanLocate` are separate subtraits,
and a dual cannot use what needs a certified enclosure. What is left is
*which files may NAME a bound*. Rust can seal who may **implement** a
trait, and never who may **name** it. So that is a question about text
at a path, which is what a grep reads.

The fourth guards a property of the **whole program**. Whether this
enclosure can straddle zero depends on its callers, and a refactor
changes it silently. No type or lint knows it. So the gate bans the
spelling, with an allowlist, and counts the spellings that it cannot
match against a register. `no-ambient-env.sh` is a grep because its
subject is the text itself.

### The four alternatives, against the four gates

| Instead of a grep | Why not |
| --- | --- |
| `clippy::disallowed_*` | it bans a *path*. None of these rules does: `Bounds` may be named, only not beside another bound or outside a ratified file |
| a proc-macro | it sees only the item that it is put on, so it holds only where someone remembered it, and shows nothing where they did not |
| a `syn` binary under `tools/` | it parses, and resolves no names. What a parser adds, `lib.sh`'s statement view already gives. It costs a build |
| `dylint` | it is the only one that sees more: **a bound reached through an alias** (`trait ArcCarrierScalar: Decide + Bounds`, then `T: ArcCarrierScalar`), and what is inside `include!` and `macro_rules!` |

`dylint` has three costs. It needs an exact nightly toolchain beside the
pinned stable one, and a driver that stops building takes its gate with
it. It adds a compile to a step that runs no cargo. And its rule leaves
this directory, which is then no longer the whole roster.

### The ruling, and what is a finding rather than a ruling

What each tool catches and costs is a fact. Weighing the one gap against
the three costs is a judgement, and Ev made it (2026-09-06, PR 2067):

> **The four gates stay greps, and the alias gap stays registered where it is disclosed rather than buying a `dylint` row for it.**

The gap is disclosed in the headers of `bounds-allowlist.sh` and
`no-extra-real-bounds.sh`. If the weighing changes, by a second real gap
or `dylint` on stable, propose a revision to this page, discussed with
Ev first.

## What a census compares the tree against

A *census* is a gate or test that reads source text and checks it
against a rule. **It never checks it against a checked-in copy of what
the tree already says**: a count for each file, a list of names, a
snapshot. Such a copy is one fact held twice. A correct new site fails
just as a careless one does, both are fixed by editing the copy, and two
branches that each edit it merge to a number that neither tree holds.

**First name the hazard.** Where the needle only stands in for it (every
naming of a type, every token of a word), most hits are no decision, and
marking them says one thing many times. Aim at the hazard itself: a type
that makes it impossible, or a narrower rule whose every hit is a
decision.

What the census holds instead then depends on what its subject is:

- **A hazard site**, a use that needs a decision each time. Where a type
  or an API can make it a compile error, that is the check, and there is
  no census. Otherwise the decision is written at the site:
  - a hazard with a name goes in `clippy.toml`'s `disallowed-methods` or
    `disallowed-types`, and is allowed at the site by
    `#[expect(clippy::disallowed_methods, reason = "<class>: <why>")]`.
    Clippy resolves renames, and fails once the `expect` is stale;
  - one that no name catches (a constant, a pattern, a bound) carries
    `// <census>: <class> — <why>` on its line, or on the comment lines
    above it in the same statement. One `lib.sh` helper reads them, and
    fails on an unmarked site, an unknown class, and a marker with no
    site under it.
- **A debt list**, sites already ruled wrong that wait to be moved. The
  gate counts on the merge base's tree and on the change's, and fails
  when a (kind, file) count rises. A fall needs no edit. A rise that the
  rule allows is marked at its site with the `work/` row that owns it.
  The gate is deleted with the last site.
- **A second copy of a surface** (a binding roster, a tag inventory).
  What follows a convention is derived from the code. Only real
  exceptions are written, each at its site with its reason.

What a gate compares with today, for every gate that holds a count or a pin
against the base: the base's count and, where a PR merges main into another
branch, what main brought. `lib.sh` ("WHAT A RATCHET COMPARES WITH") names the
commits and `census_ratchet.py` states the rule.

**A source-reading check runs inside the merge gate on every PR that can
change what it reads.** A gate here does, and so does a clippy lint, and
a fast test that reads only its own crate's source. A test in nextest's
slow set does not, since it runs on PRs that edit its own file. Nor does
a test that reads another crate's files, since a PR tests only the
crates that it edits, and `closure.yml` is outside the gate.

## What a gate proves, and what it does not

The `lint` job runs the gates only when the change filter's `run_build`
is true. So a change that is classed as docs only (`TIER=docs`) runs
none of them.
