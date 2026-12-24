# Font readers

The sources of the font readers that `crates/text-outlines` carries as
files. A reader is a font library behind one call ([`CALL.md`](CALL.md)),
built as a WebAssembly file and named by its hash. The design is
`docs/DESIGN.md` `[variables.text]`.

| | |
|---|---|
| `harfrust-0.16.2/` | the published reader: harfrust 0.16.2 (shaping) and skrifa 0.50.0 (outlines) |
| `harfrust-0.12.0/` | the same over harfrust 0.12.0 and skrifa 0.44.0. It is not published: the tests run it beside the other |
| `native-check/` | holds the newest reader's answers to what its libraries give when they are called directly |
| `build.sh` | builds one reader to the bytes that name it |
| `check.sh` | what CI runs: builds each again, compares the hash and the licence notices, and runs `native-check` |
| `licences.py` | writes the notices of what a reader is built from |

None of this is in the kernel's workspace, so no font library is in the
kernel's dependency graph. Each directory is a cargo root with a lockfile
of its own, so that no change to one moves the bytes of another.

## A published reader never changes

Documents name it. Its source stays as it was built, its lockfile
included, and CI builds it again whenever this directory changes. The
hash holds for the Rust version in its `rust-toolchain.toml` **on an
x86-64 Linux host**. The same version on another kind of machine builds
other bytes, so `build.sh` refuses any other host by name. On a Mac,
`check.sh` needs an x86-64 Linux container.

`build.sh` takes this machine's paths out of the file. Without it the
bytes hold the builder's home directory.

## Publishing another

1. Copy the newest reader's directory, and change the copy.
2. Give it a row in `check.sh`, and run `check.sh --write`.
3. List its hash last in `crates/text-outlines/src/readers.rs`, which
   makes it the one that new text is written with. Every one before it
   stays.
4. Move `native-check` to its libraries.
