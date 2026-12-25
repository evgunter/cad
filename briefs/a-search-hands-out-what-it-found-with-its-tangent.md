# Unit: a search hands out what it found with its tangent (`pair_held`, `pair_section`'s `witness`)

Row: `work/scalar/places-held-at-t-re-enter-through-from-computed.md`; its parent (P1) is `from-computed-claims-a-zero-tangent-at-a-dual.md`. Common brief: `briefs/implementer-common.md`. Rule: `crates/geom-core/README.md` DL5.1 to DL5.3. Branch `scalar/a-search-hands-out-what-it-found` from PR 10875's head (`7d0e6e64f13`), whose fix pass you merge when it lands. Letter M, tier SINGLE.

Built on your own reading of 2026-12-25 (00:00Z), which I take as it stands: both numbers are found, `pair_held`'s zero tangent is thrown away by `tangent::meeting` since PR 10129, and the witness can still be stored with one where the second search fails.

**What closes a mark here is a type, and not the tangent alone.** The end state is that `from_computed` leaves the dual by type (PR 10892's draft: 38 lines stop compiling). So putting the tangent on at the exit is half of it: a loop generic over `Decide` that enters its iterate through `from_computed` is still one of the 38. The iterate has to run where there is no tangent, the value channel, and the found pair has to become a `T` in one place, where the equations that it solves give the tangent (`StoresFoot::carried` is that place's shape). Look first at whether the search can take the two carriers on `T::Value` and hand its pair to the reader as values, so that no caller can hold a pair at `T` whose tangent is not yet true. If that costs much more than threading a bound, say what it costs before you build it.

- **`pair_held`** has more than one caller (the walk's windows, the pose's polish). What each does with the pair: is it stored through `meeting`, or read as a window, a gap, an end that is held to the bit?
- **`witness`**: the run's ends are a window, and enter as places. The fallback that keeps the witness carries the foot's tangent. The march is `f64` only, so no dual has a run today: a component built by hand is the test, and the row says so.
- **At `Sym` over `f64`** the pair's point branch stays as it is: `editor-core`'s coincidence door reads those symbols. Name the rows that hold it, and count what moves in the symbolic suites.
- **At `f64`**, nothing, to the bit.

**Then** the row's sentences that say a body stores the polish's iterate come right, here and on PR 10875's branch (in its fix pass: yes, do that there).
