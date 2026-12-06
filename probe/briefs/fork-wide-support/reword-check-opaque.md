# Is the passage's last sentence true of the tree?

E12's reworded passage merged (PR 8421) with the exception all three
of you asked for. Its second paragraph ends:

> Such a value is one real, with one exception: an expression that
> contains a value found by iteration in a box of real width. A value
> found that way has no expression in the parameters, so it does not
> move in this sense, but it is an unknown function of them and its
> interval encloses that function's whole range (the frontier, named
> below).

Each of your corrections said such a value's "interval encloses a
family". The read-door implementer has since reported, measured on its
branch:

> reading an OPAQUE value's minted number as its enclosure is unsound:
> `from_computed` mints proposals admitted "within the band" of their
> point and iterates, not enclosures of their real over the box.
> Measured: with it, the ±0.4 tilted cut refused 25 leaves in
> [-0.1, 0.16] as a NAMED turn where every f64 member equals the
> witness (main certifies them).

and `Real::from_computed`'s doc in `crates/geom-core/src/real.rs` says
"the value is `Real::from_f64`'s", and DL5.2 (the geom-core README,
"Reading a bracket where nothing certifies") says which code may call
it.

## What is asked

Check it in the tree, not from memory (`Real::from_computed` at
`Interval` and at `Sym`; `solved::decide_admit`; one or two callers
that mint a foot or a root over a box; E12's "The frontier, named"
paragraph), then answer:

1. Over a box of real width, what IS the value channel of a value
   found by iteration: an enclosure of the quantity at every member, a
   point admitted by a check, or sometimes one and sometimes the other
   (say which callers)?
2. Is the passage's last sentence true? If not, the exact words that
   are, and what a reader that takes such a value's ends is entitled
   to conclude.
3. Does anything else in the passage, or in the two other edits PR
   8421 made, lean on the false reading?

Short. Cite by name.
