import gdb,time,collections,json,os,threading
N=int(os.environ.get('N','150')); OUT=os.environ['OUT']
gdb.execute('set pagination off'); gdb.execute('set print thread-events off')
S=[]
def once():
    for th in gdb.selected_inferior().threads():
        try:
            th.switch(); f=gdb.newest_frame(); st=[]
            while f is not None and len(st)<70:
                n=f.name()
                if n: st.append(n)
                f=f.older()
            S.append(st)
        except gdb.error as e: pass
for i in range(N):
    t=threading.Timer(1.0,lambda: os.kill(gdb.selected_inferior().pid,2)); t.start()
    try: gdb.execute('continue',to_string=True)
    except gdb.error as e: print(e); break
    if gdb.selected_inferior().pid==0: break
    once()
    if i%20==19: json.dump(S,open(OUT,'w'))
json.dump(S,open(OUT,'w'))
gdb.execute('detach')
