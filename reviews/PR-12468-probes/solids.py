"""A 600 m plate drawn down to near y = 0, along a shallow leg to a written
height, and up; and a block typed at the corner those numbers fix."""
import subprocess, os, sys
from drive import *
L = []
for s, run in ((1e-2, 60), (1e-3, 60), (1e-4, 60), (1e-5, 60), (2e-6, 90), (5e-7, 90)):
    for far in ('600.807', '950.065'):
        down = float(far) - 0.05; lo = float(far) - down; to = float(f(lo + s*run, 9))
        pre = f'S 0 {far} W 0 -1 L {down!r} W 1 {s!r} Y {to!r}'
        x = float(exact(pre)[0]); top = '300'
        off = {t: abs(d(probe(t, ['q|'+pre])[0][0])-x) for t in ('base', 'rev')}
        A = pre + f' W 0 1 Y {top} P 0.5 {far} C'
        B = f'S {x!r} {to!r} P {x+10!r} {to!r} P {x+10!r} {top} P {x!r} {top} C'
        L.append((f"1:{1/s:.0f} from {far} off {off['base']:.0e}/{off['rev']:.0e}", A, B))
for eps in sys.argv[1:] or ('1e-9', '1e-6', '1.37e-12'):
    for t in ('base', 'rev'):
        if not os.path.exists(f'{S}/s-{t}/target/release/solid'): continue
        print(f'== eps {eps} {t}'); r = subprocess.run([f'{S}/s-{t}/target/release/solid'], input='\n'.join('|'.join(l) for l in L), text=True, capture_output=True, env={**os.environ, 'CAD_TOLERANCE_EPS': eps}); print(r.stdout, r.stderr[-1500:])
