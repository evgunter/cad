RING-OUTSIDE LANE, delta-review fixes pushed: head 7d034c328 (one commit on 2513a7ab1). Not pushing again.
1. trimmed.rs:2975-2979 (`trim_orientation`'s doc): now "On this lane it runs before the fill, so it is what names such a ring; without it, a ring wound with its outer loop and filled as a hole would be refused only at the accept, by the fill's hand (`region::require_fill_bounds_face`), under words for another cause." Prose sweep `rg -n 'classify_faces' crates/mesh`, each hit's sentence:
 - trimmed.rs:363, :1391; planar.rs:215, :535: symbol uses, no prose.
 - trimmed.rs:2977: the stale one, fixed above (now names require_fill_bounds_face).
 - trimmed.rs:3514 "the even-odd reading (`region::classify_faces`) is what makes a ring's inside a hole": true, claims no refusal; kept.
 - region.rs:40 (Sides' crossings are classify_faces' input), :90 (require_a_region reads the parities classify_faces takes), :170 (require_fill_bounds_face checks "the fill classify_faces read"): true, no refusal claimed; kept. region.rs:120 is the fn itself.
2. types.rs:311-313 (`ChordedLoopsDoNotBoundFace` doc): "Where this is read on a planar face whose ring is wound with its outer loop, the face refuses [`Self::TrimLoopOrientation`] instead."
3. planar_fill_rows.rs:43-45: "It pins the name: red where the lane reports the failed hand under the chord words, or does not read the hand at all."
4. region.rs:218 `assert_ne!` (was debug_assert_ne!), every build; region.rs:205-206 one comment at the filter: the notch row (`planar::fill_rows`) is what guards it. Your correction to my item 5 taken: my mutation replaced the assertion with a refusal, so the two slit rows went red by that, not by the filter; with the filter dropped and the assertion off, only the notch row reds.
RAN before the push (own target dir): `cargo nextest run --profile ci -p mesh` 504/504; `-p mesh --features budget --profile ci` 512/512; `cargo clippy -p mesh --all-targets --all-features -- -D warnings` clean; `cargo fmt --check -p mesh` clean.
Probe 47987289742 (cc1da27d0) still in progress at 05:08Z; its result follows by message only.
