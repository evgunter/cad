"""A census that only falls, held against the same census of the merge base's
tree and of each commit of main the change merges in.

Read through `lib.sh`'s `gate_ratchet`, so every gate that uses it follows a
moved file, credits a split one and reads a cited rise the same way. A gate
runs its counter on the working tree and on each compared commit's
(`gate_base_tree`) and hands the outputs here; there is no table to edit, so
a change that clears a site does nothing but clear it.

    census_ratchet.py [--by-name] NOW BASE RENAMES [CARRIED RENAMES]...

NOW, BASE and each CARRIED hold the counter's `COUNT KIND N PATH` lines (any
other line is ignored); NOW may also hold `ALLOW KIND N PATH ROW` lines, the
sites a cited `work/` row admits above the base (engine-leaves' readers).
RENAMES holds `OLD NEW` pairs, git's rename detection between that commit
and the tree. Prints, per (kind, group) whose count rose:

    RAISED kind path: before -> now
    CITED kind path: before -> now (rows)   a rise within what ALLOW admits

A RISE IS ABOVE EVERY COMPARED COMMIT. Each commit gives its own excess, the
sites the tree holds above it; the smallest is this change's raise, and
`before` is the count it leaves. So a count the merge brought from main is no
rise, and one raised on top of it is a rise from main's count. Where the
branch and main each raised one file, the merged sum is above both and reds:
the branch then holds more than main there, which its landing on main would
red on, by the same amount or more. Where the branch cleared a site main
still has, bringing it back passes: it is above the base and not above main.

A COUNT FOLLOWS A MOVE: a base count on OLD is held as one on NEW.

A SPLIT FILE NAMES ITS ORIGIN with a `// census-origin: OLD_PATH`
comment (OLD_PATH as the base holds it, repo-relative). Every file that
names one origin is summed with the origin itself, in the base and in
the tree alike, and the sum is held to the base's. So the marker moves
sites between files and never raises the total: a new site in a file
that names an unchanged origin is red. Once the split is in the base the
marker does nothing a reader needs, and may go.

Moves and origins are read against each commit by its own RENAMES, so a
group's files can fall in other groups there; its excess over that commit is
the sum over the groups its files fall in. With `--by-name` (a pin file's
entries, whose PATH may hold spaces) neither is followed.

`python3 census_ratchet.py --selftest` checks the rule against a table;
`scripts/run-gates.sh --selftest` runs it.
"""
import os
import re
import sys

ORIGIN = re.compile(r'//.*\bcensus-origin:\s*(\S+)')


def read(path):
    counts, allow = {}, {}
    with open(path, encoding='utf-8') as fh:
        for line in fh:
            parts = line.split()
            if len(parts) >= 4 and parts[0] == 'COUNT':
                key = (parts[1], ' '.join(parts[3:]))
                counts[key] = counts.get(key, 0) + int(parts[2])
            elif len(parts) >= 5 and parts[0] == 'ALLOW':
                key = (parts[1], parts[3])
                n, rows = allow.get(key, (0, set()))
                allow[key] = (n + int(parts[2]), rows | set(parts[4:]))
    return counts, allow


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


class Held:
    """The tree's counts beside one commit's, grouped by that commit's moves."""

    def __init__(self, now, came, counts, renames):
        self.came = came
        self.was, self.held = {}, {}
        with open(renames, encoding='utf-8') as fh:
            self.went = dict(line.split()[:2] for line in fh if len(line.split()) >= 2)
        for (kind, path), n in read(counts)[0].items():
            key = (kind, self.group(self.went.get(path, path)))
            self.was[key] = self.was.get(key, 0) + n
        for (kind, path), n in now.items():
            key = (kind, self.group(path))
            self.held[key] = self.held.get(key, 0) + n

    def group(self, path):
        origin = self.came.get(path)
        return self.went.get(origin, origin) if origin else path

    def excess(self, kind, paths):
        """The sites the tree holds above this commit in the groups `paths` fall in."""
        keys = {(kind, self.group(path)) for path in paths}
        return sum(max(0, self.held.get(k, 0) - self.was.get(k, 0)) for k in keys)


def ratchet(args):
    """The RAISED and CITED lines."""
    by_name = args[0] == '--by-name'
    if by_name:
        args = args[1:]
    now, allow = read(args[0])
    came = {} if by_name else origins({p for _, p in now})
    base, *carried = [Held(now, came, *args[i : i + 2]) for i in range(1, len(args), 2)]

    out, files, admits = [], {}, {}
    for kind, path in now:
        files.setdefault((kind, base.group(path)), []).append(path)
    for (kind, path), (n, rows) in allow.items():
        key = (kind, base.group(path))
        m, r = admits.get(key, (0, set()))
        admits[key] = (m + n, r | rows)
    for key in sorted(files, key=lambda k: (k[1], k[0])):
        rise = min(held.excess(key[0], files[key]) for held in (base, *carried))
        if rise == 0:
            continue
        total = base.held[key]
        extra, rows = admits.get(key, (0, set()))
        if rise <= extra:
            out.append(f'CITED {key[0]} {key[1]}: {total - rise} -> {total} ({"; ".join(sorted(rows))})')
        else:
            out.append(f'RAISED {key[0]} {key[1]}: {total - rise} -> {total}')
    return out


# (what, the tree's counts, [(a commit's counts, its renames), ...], the lines).
# A path's count is `path=n`, a split file's `path=n<origin`.
_ROWS = [
    ('a rise from the base', 'f=2', [('f=1', '')], ['RAISED k f: 1 -> 2']),
    ('a fall', 'f=1', [('f=2', '')], []),
    ("main's rise, the base alone", 'f=12', [('f=11', '')], ['RAISED k f: 11 -> 12']),
    ("main's rise, merged", 'f=12', [('f=11', ''), ('f=12', '')], []),
    ("this change's on top of main's", 'f=13', [('f=11', ''), ('f=12', '')], ['RAISED k f: 12 -> 13']),
    ('main fell', 'f=11', [('f=10', ''), ('f=9', '')], ['RAISED k f: 10 -> 11']),
    ('both sides rose', 'f=13', [('f=11', ''), ('f=12', '')], ['RAISED k f: 12 -> 13']),
    ('a site the branch cleared, back', 'f=10', [('f=8', ''), ('f=10', '')], []),
    ('two files, each from its own side', 'f=2 g=2', [('f=2 g=1', ''), ('f=1 g=2', '')], []),
    ('the second of two carried commits', 'f=3', [('f=1', ''), ('f=2', ''), ('f=3', '')], []),
    ('main moved and raised', 'new=12', [('old=10', 'old new'), ('new=12', '')], []),
    ('main raised what the branch moved', 'new=12', [('new=10', ''), ('old=12', 'old new')], []),
    ('a rise on a file both moved', 'new=13', [('old=10', 'old new'), ('old=12', 'old new')], ['RAISED k new: 12 -> 13']),
    (
        'main moved a file, split it and raised a half',
        'new=4 half=7<old',
        [('old=10', 'old new'), ('new=4 half=7', '')],
        [],
    ),
    (
        'a rise in one of those halves',
        'new=4 half=8<old',
        [('old=10', 'old new'), ('new=4 half=7', '')],
        ['RAISED k new: 11 -> 12'],
    ),
    ("a cited rise on top of main's", 'f=14 !f=2', [('f=11', ''), ('f=12', '')], ['CITED k f: 12 -> 14 (row)']),
    ("one more than cited, on top of main's", 'f=15 !f=2', [('f=11', ''), ('f=12', '')], ['RAISED k f: 12 -> 15']),
]


def _selftest():
    import tempfile

    home = os.getcwd()
    with tempfile.TemporaryDirectory() as tmp:
        os.chdir(tmp)
        try:
            for what, now, commits, want in _ROWS:
                args = []
                for i, (counts, renames) in enumerate([(now, None), *commits]):
                    lines = []
                    for word in counts.split():
                        path, _, n = word.lstrip('!').partition('=')
                        n, _, origin = n.partition('<')
                        lines.append(f'ALLOW k {n} {path} row' if word[0] == '!' else f'COUNT k {n} {path}')
                        if renames is None:
                            with open(path, 'w', encoding='utf-8') as fh:
                                fh.write(f'// census-origin: {origin}\n' if origin else '')
                    files = [(f'counts.{i}', '\n'.join(lines))]
                    if renames is not None:
                        files.append((f'renames.{i}', renames))
                    for name, text in files:
                        with open(name, 'w', encoding='utf-8') as fh:
                            fh.write(text)
                        args.append(name)
                got = ratchet(args)
                assert got == want, f'{what}: {got}, not {want}'
            with open('now', 'w', encoding='utf-8') as fh:
                fh.write('COUNT k 1 Reason a.rs::one\nCOUNT k 1 Reason b.rs::two\n')
            with open('was', 'w', encoding='utf-8') as fh:
                fh.write('COUNT k 1 Reason a.rs::one\n')
            open('none', 'w', encoding='utf-8').close()
            got = ratchet(['--by-name', 'now', 'was', 'none'])
            assert got == ['RAISED k Reason b.rs::two: 0 -> 1'], f'a name with a space: {got}'
        finally:
            os.chdir(home)
    print(f'census_ratchet selftest OK: {len(_ROWS) + 1} rows')


if __name__ == '__main__':
    if sys.argv[1:] == ['--selftest']:
        _selftest()
    else:
        for line in ratchet(sys.argv[1:]):
            print(line)
