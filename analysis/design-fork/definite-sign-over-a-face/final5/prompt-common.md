# Ev asks: are the two kinds of definite sign represented differently?

Ev's comment on the `[ev]` PR, on the shorter text, verbatim:

> this is better but i am confused by "A definite sign says
>   either that every point stands past the band on one side, or that some
>   point does." - are these represented differently?

Ev probes fudged invariants and one word that means two things, favours structural enforcement over run-time discipline, and prefers text that says what a thing is. The text as it stands is `final4/text.md`.

## Asked of each of you

1. **The fact, on this tree** (your worktree; cite by name, read the code, do not answer from memory): as what type does each kind reach its consumers today? At least: `geom_core::k_stats::decide_across`'s result; the split's `face_alignment` (`Oblique`) and what `rules.rs` does with it; the pair door's `PairVerdict::Apart`; `torus_pair_witnessed`'s apart; a split vertex's class against the plane. Can a consumer holding one tell which claim it was given, "every point past the band on one side" or "some point past it"? Name one consumer that needs the first and one that needs only the second, and say whether any consumer today takes the second where it needs the first.
2. **The final state.** In the state you recommended, are the two represented differently (two types, two names), and is that already what your first report's type proposal meant? Is "a definite sign" the right single name for both, or is it one word hiding two claims: should one of them keep the name and the other have its own (which, and what)? Weigh it on the final state of the code, not on the size of the change.
3. **The text.** Give the replacement for that sentence, and for any sentence that must change with it, in the shortest true form, so that a reader is never told one name for two claims unless the two really are one thing to every consumer.
4. **For Ev, five lines at most:** the answer to "are these represented differently?", today and under the text.

Write to the path you are given, 45 lines at most. No build needed; same rules of work as before; do not name yourself, your model or another lane.
