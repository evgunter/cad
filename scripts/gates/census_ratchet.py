"""A census that only falls: this tree's counts held to what the change
started from.

Read through `lib.sh`'s `gate_ratchet`, so every gate that uses it follows a
moved file, credits a split one and reads a cited rise the same way. A gate
runs its counter on the working tree and on each compared commit's
(`gate_base_tree`) and hands the outputs here; there is no table to edit, so
a change that clears a site does nothing but clear it.

    census_ratchet.py [--by-name] NOW [ROLE COUNTS RENAMES]...

NOW and each COUNTS hold the counter's `COUNT KIND N PATH` lines (any other
line is ignored); NOW may also hold `ALLOW KIND N PATH ROW` lines, the sites a
cited `work/` row admits above the rest (engine-leaves' readers). RENAMES
holds `OLD NEW` pairs, git's rename detection between that commit and the
tree. ROLE says what the commit is:

    base   the change's base, once
    main   a commit of main the change merges in, which the base lacks
    fork   a commit where the base and those parted

Prints, per (kind, group) whose count rose:

    RAISED kind path: before -> now
    CITED kind path: before -> now (rows)   a rise within what ALLOW admits

THE RULE. `before` is what the change may hold: the base's count and what main
brought, and a count above it is a rise. Main brought what it holds above the
fork, or nothing where it holds less. With no main or no fork, it brought
nothing and the base alone decides.

This is the count git's three-way merge would leave, but for these:
- Main cleared sites since the fork: the base's own count still stands, since
  the branch may have cleared the same ones. A site of the change's own can
  take the place of one main cleared.
- Several main commits: the most any holds is main's count. They share
  history, so adding their raises would count some twice; a raise each made
  alone is under-counted, which errs toward red.
- Several forks (main and the branch each merged the other): the most any
  holds is the fork's. Where two of them each raised one group alone, what
  main brought is over-counted by the smaller raise.
- The branch and main added the same site alike: it is brought once more than
  it is there. Counts cannot tell that from two sites.
- The branch and main cleared the same site alike, and main added another: what
  main brought reads as nothing, so the merge itself reds. Counts cannot tell
  that from a site the change adds where the branch had cleared one.
Where a site of the change's own passes by one of these, the branch holds more
than main there, so its landing on main reds.

A COUNT FOLLOWS A MOVE: a count on OLD is held as one on NEW.

A SPLIT IS CREDITED THROUGH ITS ORIGIN. A file that holds sites which
came from another names it, `// census-origin: OLD_PATH`; its counts and
that origin's (under its new name, if git moved it) are summed in every
compared commit and the tree alike, and the sums are compared. So the marker
moves sites between files and never raises the total: a new site in a file
that names an unchanged origin is red. Once the split is in the base the
marker does nothing a reader needs, and may go.

Moves are read against each commit by its own RENAMES, and files that any of
them puts in one group are one group throughout. With `--by-name` (a pin
file's entries) neither a move nor an origin is followed.

`python3 census_ratchet.py --selftest` checks the rule against a table;
`scripts/run-gates.sh --selftest` runs it.
"""
import os
import re
import sys

ORIGIN = re.compile(r'//.*\bcensus-origin:\s*(\S+)')


def read(path):
    """A counter's output: `{(kind, path): n}` and `{(kind, path): (n, rows)}`.
    A COUNT's path is the rest of its line as it stands, spaces and all."""
    counts, allow = {}, {}
    with open(path, encoding='utf-8') as fh:
        for line in fh:
            word, *parts = line.rstrip('\n').split(' ', 3)
            if word == 'COUNT' and len(parts) == 3:
                key = (parts[0], parts[2])
                counts[key] = counts.get(key, 0) + int(parts[1])
            elif word == 'ALLOW' and len(parts) == 3:
                name, *rows = parts[2].split()
                n, had = allow.get((parts[0], name), (0, set()))
                allow[parts[0], name] = (n + int(parts[1]), had | set(rows))
    return counts, allow


def moves(path):
    with open(path, encoding='utf-8') as fh:
        return dict(line.split()[:2] for line in fh if len(line.split()) >= 2)


def origins(paths):
    """`{path: origin}` for every counted file that names one."""
    out = {}
    for path in paths:
        if not os.path.isfile(path):
            continue
        with open(path, encoding='utf-8', errors='replace') as fh:
            for line in fh:
                m = ORIGIN.search(line)
                if m:
                    out[path] = m.group(1)
                    break
    return out


def ratchet(args):
    """The RAISED and CITED lines."""
    by_name = args[0] == '--by-name'
    if by_name:
        args = args[1:]
    now, allow = read(args[0])
    compared = [(args[i], read(args[i + 1])[0], moves(args[i + 2])) for i in range(1, len(args), 3)]

    # Each name's group, as a chain that ends at the group's own name: the
    # origin's in the base, which is compared first.
    joined = {}

    def group(path):
        while path in joined:
            path = joined[path]
        return path

    if not by_name:
        for path, origin in sorted(origins({p for _, p in now}).items()):
            for _, _, went in compared:
                a, b = group(path), group(went.get(origin, origin))
                if a == path != b:
                    joined[a] = b
                elif a != b:
                    joined[b] = a

    def grouped(counts, went):
        out = {}
        for (kind, path), n in counts.items():
            key = (kind, group(path if by_name else went.get(path, path)))
            out[key] = out.get(key, 0) + n
        return out

    held = grouped(now, {})
    counts = {'base': [], 'main': [], 'fork': []}
    for role, was, went in compared:
        counts[role].append(grouped(was, went))
    [base], main, fork = counts.values()
    admits = {}
    for (kind, path), (n, rows) in allow.items():
        m, had = admits.get((kind, group(path)), (0, set()))
        admits[kind, group(path)] = (m + n, had | rows)

    out = []
    for key in sorted(held, key=lambda k: (k[1], k[0])):
        before = base.get(key, 0)
        if main and fork:
            before += max(0, max(c.get(key, 0) for c in main) - max(c.get(key, 0) for c in fork))
        if held[key] <= before:
            continue
        extra, rows = admits.get(key, (0, set()))
        line = f'{key[0]} {key[1]}: {before} -> {held[key]}'
        out.append(f'CITED {line} ({"; ".join(sorted(rows))})' if held[key] <= before + extra else f'RAISED {line}')
    return out


# (what, the tree's counts, the compared commits, the lines). A path's count is
# `path=n`, a split file's `path=n<origin`, a cited row's `!path=n`. A commit is
# (role, counts) or (role, counts, renames).
_ROWS = [
    ('a rise from the base', 'f=2', [('base', 'f=1')], ['RAISED k f: 1 -> 2']),
    ('a fall', 'f=1', [('base', 'f=2')], []),
    ('main raised, the base alone', 'f=12', [('base', 'f=11')], ['RAISED k f: 11 -> 12']),
    ('main raised', 'f=12', [('base', 'f=11'), ('main', 'f=12'), ('fork', 'f=11')], []),
    (
        'one more than main raised',
        'f=13',
        [('base', 'f=11'), ('main', 'f=12'), ('fork', 'f=11')],
        ['RAISED k f: 12 -> 13'],
    ),
    ('both sides raised', 'f=12', [('base', 'f=11'), ('main', 'f=11'), ('fork', 'f=10')], []),
    (
        'one more than both sides raised',
        'f=13',
        [('base', 'f=11'), ('main', 'f=11'), ('fork', 'f=10')],
        ['RAISED k f: 12 -> 13'],
    ),
    (
        'the branch cleared a site main still has, and one is added',
        'f=2',
        [('base', 'f=1'), ('main', 'f=2'), ('fork', 'f=2')],
        ['RAISED k f: 1 -> 2'],
    ),
    ('both sides cleared one site', 'f=1', [('base', 'f=1'), ('main', 'f=1'), ('fork', 'f=2')], []),
    (
        'main cleared a site, and one is added',
        'f=3',
        [('base', 'f=2'), ('main', 'f=1'), ('fork', 'f=2')],
        ['RAISED k f: 2 -> 3'],
    ),
    ('two files, each from its own side', 'f=2 g=2', [('base', 'f=2 g=1'), ('main', 'f=1 g=2'), ('fork', 'f=1 g=1')], []),
    ('no fork', 'f=2', [('base', 'f=1'), ('main', 'f=2')], ['RAISED k f: 1 -> 2']),
    (
        'two main commits, the first the higher',
        'f=4',
        [('base', 'f=1'), ('main', 'f=3'), ('main', 'f=2'), ('fork', 'f=1')],
        ['RAISED k f: 3 -> 4'],
    ),
    (
        'two main commits, the last the higher',
        'f=4',
        [('base', 'f=1'), ('main', 'f=2'), ('main', 'f=3'), ('fork', 'f=1')],
        ['RAISED k f: 3 -> 4'],
    ),
    (
        'two forks, the first the higher',
        'f=4',
        [('base', 'f=2'), ('main', 'f=3'), ('fork', 'f=2'), ('fork', 'f=1')],
        ['RAISED k f: 3 -> 4'],
    ),
    (
        'two forks, the last the higher',
        'f=4',
        [('base', 'f=2'), ('main', 'f=3'), ('fork', 'f=1'), ('fork', 'f=2')],
        ['RAISED k f: 3 -> 4'],
    ),
    (
        'main moved a file and raised it',
        'new=12',
        [('base', 'old=10', 'old new'), ('main', 'new=12'), ('fork', 'old=10', 'old new')],
        [],
    ),
    (
        'one more, on a file main moved',
        'new=13',
        [('base', 'old=10', 'old new'), ('main', 'new=12'), ('fork', 'old=10', 'old new')],
        ['RAISED k new: 12 -> 13'],
    ),
    (
        'main raised a file the branch moved',
        'new=12',
        [('base', 'new=10'), ('main', 'old=12', 'old new'), ('fork', 'old=10', 'old new')],
        [],
    ),
    (
        'main moved a file, split it and raised a half',
        'new=4 half=7<old',
        [('base', 'old=10', 'old new'), ('main', 'new=4 half=7'), ('fork', 'old=10', 'old new')],
        [],
    ),
    (
        'one more in one of those halves',
        'new=4 half=8<old',
        [('base', 'old=10', 'old new'), ('main', 'new=4 half=7'), ('fork', 'old=10', 'old new')],
        ['RAISED k new: 11 -> 12'],
    ),
    (
        "main's raise is brought once to a file the branch had split",
        'new=6 half=7<old',
        [('base', 'new=5 half=5'), ('main', 'old=12', 'old new'), ('fork', 'old=10', 'old new')],
        ['RAISED k old: 12 -> 13'],
    ),
    ('a cited rise', 'f=14 !f=2', [('base', 'f=11'), ('main', 'f=12'), ('fork', 'f=11')], ['CITED k f: 12 -> 14 (row)']),
    (
        'one more than cited',
        'f=15 !f=2',
        [('base', 'f=11'), ('main', 'f=12'), ('fork', 'f=11')],
        ['RAISED k f: 12 -> 15'],
    ),
]

# `--by-name`: (what, the tree's lines, the base's, its renames, the lines).
# `half` names `old` as its origin.
_NAMED_ROWS = [
    ('a new name with a space', ['1 R a::one', '1 R b::two'], ['1 R a::one'], '', ['RAISED k R b::two: 0 -> 1']),
    ('a name whose spaces changed', ['1 R  a'], ['1 R a'], '', ['RAISED k R  a: 0 -> 1']),
    ('a name of spaces', ['1   '], [], '', ['RAISED k   : 0 -> 1']),
    ('an origin is not followed', ['1 half'], ['1 old'], '', ['RAISED k half: 0 -> 1']),
    ('a move is not followed', ['1 new'], ['1 old'], 'old new', ['RAISED k new: 0 -> 1']),
]


def _selftest():
    import tempfile

    def write(name, text):
        with open(name, 'w', encoding='utf-8') as fh:
            fh.write(text)
        return name

    def lines(counts):
        out = []
        for word in counts.split():
            path, _, n = word.lstrip('!').partition('=')
            n = n.partition('<')[0]
            out.append(f'ALLOW k {n} {path} row\n' if word[0] == '!' else f'COUNT k {n} {path}\n')
        return ''.join(out)

    home = os.getcwd()
    with tempfile.TemporaryDirectory() as tmp:
        os.chdir(tmp)
        try:
            for what, now, commits, want in _ROWS:
                for word in now.split():
                    path, _, count = word.lstrip('!').partition('=')
                    origin = count.partition('<')[2]
                    write(path, f'// census-origin: {origin}\n' if origin else '')
                args = [write('now', lines(now))]
                for i, (role, counts, *went) in enumerate(commits):
                    args += [role, write(f'counts.{i}', lines(counts)), write(f'moves.{i}', ''.join(went))]
                got = ratchet(args)
                assert got == want, f'{what}: {got}, not {want}'
            write('half', '// census-origin: old\n')
            for what, now, base, went, want in _NAMED_ROWS:
                now, base = (write(n, ''.join(f'COUNT k {x}\n' for x in xs)) for n, xs in (('now', now), ('base', base)))
                got = ratchet(['--by-name', now, 'base', base, write('moves', went)])
                assert got == want, f'{what}: {got}, not {want}'
        finally:
            os.chdir(home)
    print(f'census_ratchet selftest OK: {len(_ROWS) + len(_NAMED_ROWS)} rows')


if __name__ == '__main__':
    if sys.argv[1:] == ['--selftest']:
        _selftest()
    else:
        for line in ratchet(sys.argv[1:]):
            print(line)
