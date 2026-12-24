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
of its own, so that what one is built from does not move with another.
`harfrust-0.12.0` alone takes most of its source from the reader that it
stands beside, which never changes once it is published.

## A published reader never changes

Documents name it. Its source stays as it was built, its lockfile
included, and CI builds it again whenever this directory changes. The
hash holds for the Rust version in its `rust-toolchain.toml` **on an
x86-64 Linux host**. The same version on another kind of machine builds
other bytes, so `build.sh` refuses any other host by name. On a Mac,
`check.sh` needs an x86-64 Linux container.

`build.sh` takes this machine's paths out of the file, and lets no
`.cargo/config.toml` of this repository into the build.

## How near its numbers are

skrifa gives an outline in whole units by default. `harfrust-0.16.2` asks
it otherwise. PostScript outlines come exact from what evaluates them, to
1/65536 of a unit, as the format states them. TrueType's points are whole
and come exact, and those of a scaled part come as the library's `f32`:
within a few 1/16384ths of a unit in a letter of common size.

## Publishing another

1. Copy the newest reader's directory, and change the copy.
2. Give it a row in `check.sh`, and run `check.sh --write`.
3. List its hash last in `crates/text-outlines/src/readers.rs`, which
   makes it the one that new text is written with. Every one before it
   stays.
4. Move `native-check` to its libraries.
5. Run the tests of `text-outlines`. Those in `src/tests/rules.rs` hold the
   newest reader to the rules of the call, on fonts made for them.
