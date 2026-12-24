import subprocess, json
BIN='/home/user/review-font-r2-target/release/font-r2'
def ask(pairs, timeout=600):
    inp=''.join(f"{f}\t{t.encode().hex()}\n" for f,t in pairs)
    r=subprocess.run([BIN],input=inp.encode(),capture_output=True,timeout=timeout)
    if r.returncode: print('EXIT',r.returncode,r.stderr.decode()[-2000:])
    return [json.loads(l) for l in r.stdout.decode().splitlines()]
