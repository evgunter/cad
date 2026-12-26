"""What counting costs: the same tests by two binaries in turn, nothing logged.

cost.py <binary> <binary that counts more> <crate dir> <rounds> < names
"""
import os, subprocess, sys, time
a, b, crate, rounds = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
env = dict(os.environ, RAYON_NUM_THREADS='1', CAD_FUZZ_SEED='1', RUST_MIN_STACK='8388608', CARGO_MANIFEST_DIR=crate)
env.pop('STEP_LOG', None)
for name in map(str.strip, sys.stdin):
    best = {a: 1e9, b: 1e9}
    for _ in range(rounds):
        for x in (a, b):
            r0 = os.times()
            subprocess.run([x, '--exact', name, '--include-ignored'], cwd=crate, env=env, capture_output=True)
            r1 = os.times()
            best[x] = min(best[x], r1.children_user + r1.children_system - r0.children_user - r0.children_system)
    print(f'{best[a]:.2f} s  {best[b]:.2f} s  {best[b] / best[a] - 1:+.1%}  {name}', flush=True)
