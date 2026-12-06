import re,sys,collections
# attribute CR-* lines to the test whose PASS/FAIL line follows them
f=sys.argv[1]
buf=[];rows=[]
for line in open(f,errors='replace'):
    if line.startswith('CR-'):
        buf.append(line.rstrip('\n'))
    m=re.match(r'\s+(PASS|FAIL|SIGABRT|TIMEOUT|SIGSEGV)\s+\[\s*([\d.]+)s\]\s+\(\s*\d+/\d+\)\s+(\S+)\s+(\S+)',line)
    if m:
        rows.append((m.group(4),m.group(1),m.group(2),buf)); buf=[]
if buf: rows.append(('<unfinished>','?','?',buf))
mode=sys.argv[2] if len(sys.argv)>2 else 'summary'
seen=set()
for test,st,secs,b in rows:
    cnt=[l for l in b if l.startswith('CR-COUNT ')]
    if mode=='summary':
        print(f"{st} {secs}s {test} emb={sum(l.startswith('CR-EMB') for l in b)} nonhold={len(cnt)}")
    else:
        for l in cnt:
            parts=l.split('|')
            key=(parts[0],parts[1].strip(),parts[2][:120])
            if key in seen: continue
            seen.add(key)
            print(test,'|',l[:700])
