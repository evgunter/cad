"""Time of replay + validate at Sym<Interval> on a chain of n tangent arcs,
every radius and sweep its own symbol at a point box; least of 3 runs."""
import subprocess, os, re
from drive import S
arc = lambda k: ' G '.join(f"{'RL' if j % 2 else 'RR'} ~{2+j*.3:.1f} ~{.3+.05*j:.2f}" for j in range(k))
plain = lambda k: arc(k).replace('~', '')
for name, g in (('r and sweep symbols', arc), ('start alone a symbol', plain)):
    for k in (2, 3, 4, 5, 6, 8, 10):
        p = f'q|S ~0.5 ~600.25 W 1 0 {g(k)} G L 1.5 P 60 560 P -3 560 C'; row = []
        for t in ('base', 'rev'):
            ms, c = [], ''
            for _ in range(3):
                try: o = subprocess.run([f'{S}/p-{t}/target/release/probe'], input=p, text=True, capture_output=True, env={**os.environ, 'MODE': 'sym', 'HALF': '0'}, timeout=5).stdout
                except subprocess.TimeoutExpired: ms.append(5e3); break
                ms.append(float(o.rsplit('ms=', 1)[1])); c = ('Ok ' if '|Ok' in o else o[2:40]) + ' '.join(re.findall(r'(?:symbolic|numeric|frozen): \d+', o))
            row.append(f'{t} {min(ms):7.1f} ms {c}')
        print(f'{name}, {k:2} arcs:', ' | '.join(row), flush=True)
