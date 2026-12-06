# The measurement lane's results, as delivered (embed/corner-run-probe @ 8544713ca0)

Four messages from the measurement lane, verbatim, in order. Gate `test` env. The lane ran on an Opus implementer session; it is not a designer.

## R1

(corner-run) RESULT 1 —','R2':'(corner-run) RESULT 2 — (R) tried','R2b':'(corner-run) RESULT 2b + item 1','FINAL':'(corner-run) FINAL. Branch'}
out={}
def walk(o,acc):
if isinstance(o,str): acc.append(o)
elif isinstance(o,dict):
    for v in o.values(): walk(v,acc)
elif isinstance(o,list):
    for v in o: walk(v,acc)
for line in open(p):
if '(corner-run)' not in line: continue
try:o=json.loads(line)
except Exception: continue
acc=[];walk(o,acc)
for s in acc:
    if 'from-session="session_018u3gVH1QScEjqNmHY9QgYo"' not in s: continue
    for k,key in keys.items():
        a=s.find(key)
        if a<0: continue
        b=s.find('

## R2

(corner-run) RESULT 2 — (R) tried','R2b':'(corner-run) RESULT 2b + item 1','FINAL':'(corner-run) FINAL. Branch'}
out={}
def walk(o,acc):
if isinstance(o,str): acc.append(o)
elif isinstance(o,dict):
    for v in o.values(): walk(v,acc)
elif isinstance(o,list):
    for v in o: walk(v,acc)
for line in open(p):
if '(corner-run)' not in line: continue
try:o=json.loads(line)
except Exception: continue
acc=[];walk(o,acc)
for s in acc:
    if 'from-session="session_018u3gVH1QScEjqNmHY9QgYo"' not in s: continue
    for k,key in keys.items():
        a=s.find(key)
        if a<0: continue
        b=s.find('

## R2b

(corner-run) RESULT 2b + item 1','FINAL':'(corner-run) FINAL. Branch'}
out={}
def walk(o,acc):
if isinstance(o,str): acc.append(o)
elif isinstance(o,dict):
    for v in o.values(): walk(v,acc)
elif isinstance(o,list):
    for v in o: walk(v,acc)
for line in open(p):
if '(corner-run)' not in line: continue
try:o=json.loads(line)
except Exception: continue
acc=[];walk(o,acc)
for s in acc:
    if 'from-session="session_018u3gVH1QScEjqNmHY9QgYo"' not in s: continue
    for k,key in keys.items():
        a=s.find(key)
        if a<0: continue
        b=s.find('

## FINAL

(corner-run) FINAL. Branch'}
out={}
def walk(o,acc):
if isinstance(o,str): acc.append(o)
elif isinstance(o,dict):
    for v in o.values(): walk(v,acc)
elif isinstance(o,list):
    for v in o: walk(v,acc)
for line in open(p):
if '(corner-run)' not in line: continue
try:o=json.loads(line)
except Exception: continue
acc=[];walk(o,acc)
for s in acc:
    if 'from-session="session_018u3gVH1QScEjqNmHY9QgYo"' not in s: continue
    for k,key in keys.items():
        a=s.find(key)
        if a<0: continue
        b=s.find('
