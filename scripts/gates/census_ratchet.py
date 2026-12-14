"""A census that only falls, held against the same census of the merge base's tree.

Read by `cover-kind-match.sh`, `engine-leaves.sh` and `lever-doors.sh`,
so the three follow a moved file, credit a split one and read a cited
rise the same way. Each gate runs its counter twice, on the working tree
and on the base's (lib.sh's `gate_base_tree`), and hands both outputs
here; there is no table to edit, so a change that clears a site does
nothing but clear it.

    census_ratchet.py NOW BASE RENAMES

NOW and BASE hold the counter's `COUNT KIND N PATH` lines (any other
line is ignored); NOW may also hold `ALLOW KIND N PATH ROW` lines, the
sites a cited `work/` row admits above the base (engine-leaves' readers).
RENAMES holds `OLD NEW` pairs, git's rename detection between the base
and the tree. Prints, per (kind, group) whose count rose:

    RAISED kind path: base -> now
    CITED kind path: base -> now (rows)   a rise within what ALLOW admits

A COUNT FOLLOWS A MOVE: a base count on OLD is held as one on NEW.

A SPLIT FILE NAMES ITS ORIGIN with a `// census-origin: OLD_PATH`
comment (OLD_PATH as the base holds it, repo-relative). Every file that
names one origin is summed with the origin itself, in the base and in
the tree alike, and the sum is held to the base's. So the marker moves
sites between files and never raises the total: a new site in a file
that names an unchanged origin is red. Once the split is in the base the
marker does nothing a reader needs, and may go.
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
            if len(parts) == 4 and parts[0] == 'COUNT':
                key = (parts[1], parts[3])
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


def main():
    now, allow = read(sys.argv[1])
    base, _ = read(sys.argv[2])
    with open(sys.argv[3], encoding='utf-8') as fh:
        went = dict(line.split()[:2] for line in fh if len(line.split()) >= 2)
    came = origins({p for _, p in now})

    def group(path):
        origin = came.get(path)
        return went.get(origin, origin) if origin else path

    held, was, admits = {}, {}, {}
    for (kind, path), n in base.items():
        key = (kind, group(went.get(path, path)))
        was[key] = was.get(key, 0) + n
    for (kind, path), n in now.items():
        key = (kind, group(path))
        held[key] = held.get(key, 0) + n
    for (kind, path), (n, rows) in allow.items():
        key = (kind, group(path))
        m, r = admits.get(key, (0, set()))
        admits[key] = (m + n, r | rows)
    for key in sorted(held, key=lambda k: (k[1], k[0])):
        total, before = held[key], was.get(key, 0)
        if total <= before:
            continue
        extra, rows = admits.get(key, (0, set()))
        if total <= before + extra:
            print(f'CITED {key[0]} {key[1]}: {before} -> {total} ({"; ".join(sorted(rows))})')
        else:
            print(f'RAISED {key[0]} {key[1]}: {before} -> {total}')


if __name__ == '__main__':
    main()
