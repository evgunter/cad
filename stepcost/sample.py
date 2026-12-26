"""Samples a run's stack under gdb: one line a sample, innermost first.

OUT=<file> PERIOD=<s> gdb -q -batch -x sample.py --args <binary> --exact <test> --include-ignored
"""
import gdb, os, re, signal, threading, time
out, period = open(os.environ['OUT'], 'w'), float(os.environ['PERIOD'])
for c in ('set pagination off', 'set confirm off', 'set debuginfod enabled off', 'handle SIGINT stop nopass', 'set print frame-arguments none', 'set startup-with-shell off'):
    gdb.execute(c, to_string=True)
live = [True]
def tick():
    while live[0]:
        time.sleep(period)
        try:
            pid = gdb.selected_inferior().pid
            if pid:
                os.kill(pid, signal.SIGINT)
        except Exception:
            pass
threading.Thread(target=tick, daemon=True).start()
def clean(n):
    n = re.sub(r'<.*', '', n) if not n.startswith('<') else n
    return n
gdb.execute('run', to_string=True)
while gdb.selected_inferior().pid:
    best = []
    for t in gdb.selected_inferior().threads():
        try:
            t.switch()
            f, names = gdb.newest_frame(), []
            while f is not None and len(names) < 120:
                names.append(clean(f.name() or '?')); f = f.older()
            if any(x.startswith(('topo::', 'geom', 'sweep::')) for x in names) and len(names) > len(best):
                best = names
        except gdb.error:
            pass
    if best:
        out.write(';'.join(best) + '\n'); out.flush()
    try:
        gdb.execute('continue', to_string=True)
    except gdb.error:
        break
live[0] = False
