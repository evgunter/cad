# CAD Kernel (name pending)

A solid modeller in Rust. You describe exact solids, ask questions about
them, and export them as STEP or STL. The library is the product, and
can be used from Rust or from Python. The GUI is a thin client over it:
whatever the GUI does, your own program can do through the same API,
with no window open.

**The kernel refuses rather than guesses.** When a fillet has no corner
to sit in, a profile crosses itself, or two faces are too close to call
apart and too far apart to call one, it returns a typed error that says
what it could not decide. It does not return something merely plausible.

Nothing is published to crates.io or PyPI yet, so build from source. The
project has no name yet either. `pncad` is a placeholder, chosen to be
easy to search for.

## The GUI

```console
$ cargo run -p viewer --features app                       # an empty document
$ cargo run -p viewer --features app -- document.pncad     # open one
```

![The viewer](demos/renders-gui/montage-gui.png)

Draw profiles, extrude and revolve them, combine and split bodies, round
their edges, and repeat a body in a pattern. Drive the part from named
parameters, and watch it rebuild when you edit one. An assembly places
copies of other documents with mates, and checks whether they collide.

[`crates/viewer/README.md`](crates/viewer/README.md) has the mouse
bindings, what Linux and WSL need installed for the file dialog and the
fonts, and how to run the app with no screen. Naming the document on the
command line needs no file dialog.

## The demos

The tour builds every example model through the public API, says what it
did, checks each result, and exports it as STL and STEP:

```console
$ cd demos/tour
$ cargo run --release -- ../out                  # build, narrate, export
$ cargo run --release -- gallery ../out/gallery  # the same scenes as .pncad documents
```

![The demo corpus](demos/renders/montage.png)

The gallery writes files that the GUI opens, so it is a quick way to get
something real on screen.
[`docs/guide/examples.md`](docs/guide/examples.md) says what each demo
shows, and [`demos/README.md`](demos/README.md) how the pictures are
made.

## Using it as a library

Start with **[`docs/GUIDE.md`](docs/GUIDE.md)**. It goes from a first
model to an exported file, in both languages. Four pages go further:

- [`docs/guide/fail-loud.md`](docs/guide/fail-loud.md): the refusals,
  and how to read one.
- [`docs/guide/selecting.md`](docs/guide/selecting.md): naming a face or
  an edge, so that a later step can refer to it.
- [`docs/guide/meshing.md`](docs/guide/meshing.md): meshes, checking
  one, and STL.
- [`docs/guide/assembly.md`](docs/guide/assembly.md): parts, instances
  and mates.

From Rust, depend on the one crate `pncad`, which re-exports the rest.
For Python, see
[`crates/pncad-py/README.md`](crates/pncad-py/README.md).

The design, and what is still open in it, is
[`docs/DESIGN.md`](docs/DESIGN.md).

## Working on the kernel

```console
$ cargo build                                  # the kernel and the pncad façade
$ cargo test --doc -p pncad                    # runs every Rust block in the guide
$ ./crates/pncad-py/run-python-tests.sh        # build and exercise the bindings
$ ./scripts/doc-gate.sh                        # the rustdoc gate (all 8 cargo roots, minutes)
```

Check documentation with that gate, and not with a plain `cargo doc`. A
plain run leaves out the optional features, so it reports a correct link
to an optional item as broken. The gate builds with the features on, for
every root but one. Its header says what each pass covers, and the one
kind of broken link that it cannot see.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms
or conditions.
