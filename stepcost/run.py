"""Runs tests of one built binary one at a time, each with its own step log.

run.py <out dir> <binary> <crate dir> <seconds allowed> [name=value ...] < names

Prints a line a test: seconds, how it ended, its name.
"""
import os, subprocess, sys, time

out, binary, crate, limit = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
extra = dict(a.split('=', 1) for a in sys.argv[5:])
os.makedirs(out, exist_ok=True)
for name in (l.strip() for l in sys.stdin):
    if not name:
        continue
    env = dict(os.environ, STEP_LOG=out, RAYON_NUM_THREADS='1', CAD_FUZZ_SEED='1',
               RUST_MIN_STACK='8388608', CARGO_MANIFEST_DIR=crate, INSTA_UPDATE='no', **extra)
    if extra.get('STEP_LOG') == '':
        env.pop('STEP_LOG')
    env.setdefault('STEP_LABEL', '')
    t = time.time()
    p = subprocess.Popen([binary, '--exact', name, '--nocapture', '--test-threads=2', '--include-ignored'],
                         cwd=crate, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    try:
        text, _ = p.communicate(timeout=limit)
        how = 'ok' if p.returncode == 0 else 'fail'
    except subprocess.TimeoutExpired:
        p.kill()
        text, _ = p.communicate()
        how = 'time'
    print(f'{time.time() - t:.3f}\t{how}\t{name}', flush=True)
    for l in text.splitlines():
        if l.startswith('STEP'):
            print('   ', l, flush=True)
