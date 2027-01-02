import subprocess,re,collections
o=subprocess.run(['python3','/tmp/claude-0/s/796556516440/scratchpad/ccmp.py','base2','tip2'],capture_output=True,text=True).stdout
T=collections.defaultdict(collections.Counter)
for l in o.splitlines():
    m=re.match(r'tip2-\w+-(1e-6|1e-9|1\.37e-12)-(\d)-\d+ (\{.*?\})',l)
    if m: T[m[1]].update(eval(m[3])); T[m[1]+' off' if m[2]=='2' else m[1]+' on'].update(eval(m[3]))
for k,v in T.items(): print(k,dict(v))
