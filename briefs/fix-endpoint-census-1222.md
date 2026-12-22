# Main red: the certified-endpoint census (P0)

Read `briefs/_common-1222.md` on `embed/w3-briefs` first. Branch: `embed/endpoint-census-1222`, cut from `origin/main`. Row: `work/embed/main-red-the-endpoint-census-reads-injective-at-450-and-185-and-sym-rs-unlisted.md`.

Every PR's slow set is red on this, so speed matters. Push as soon as it is right.

**The red** (measured on main `91c6261f7c1`, `cargo test -p geom-core --test all certified_endpoint_census`):

| file | pinned | measured |
|---|---|---|
| `crates/topo/src/injective.rs` | (441, 181) | (469, 191) |
| `crates/geom-brep/src/props/quad/trimmed.rs` | (9, 3) | (11, 3) |
| `crates/geom-core/src/sym.rs` | no line | (2, 0) |
| `crates/geom/src/surfaces/along.rs` | no line | (2, 2) |

The row's own numbers (450, 185) are older. Measure again on the main you cut from.

**What to do.** Read the census's own doc in `crates/geom-core/tests/certified_endpoint_census.rs` for what the two counts mean and what a disposition owes.
1. List every new read since the pin last moved: `git log -S`/`git blame` on the read, with the PR that brought it.
2. Disposition each one: either it is behind its own `is_certified()` (name the ask), or it needs none (say why an uncertified enclosure's endpoint there can certify nothing, false-negative or not).
3. A read that is NOT safe is a soundness defect, and the reason this test exists. Fix it at its site if the fix is to ask, with a row that is red without it. If it is more than that, report it at once, before you finish the rest.
4. Re-pin the counts and extend each file's disposition text to name the new reads. Never move a number without its disposition.

`embed/rest-trim-bound` (PR 9713) and `embed/rest-head-strata` (PR 9718) are about to merge, so say whether either moves a count.

**Checks**: the census itself; the other source censuses in `geom-core`'s `all` target; fmt; clippy on every crate you touch; the rows of any code you change.

Close the row in the same branch. The review is the orchestrator's read, unless you change code; then say so at the top of the report.

**Marker**: `CENSUS DONE <head>`.
