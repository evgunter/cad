import gdb,os,time
for c in ('set pagination off','set confirm off','set debuginfod enabled off','set startup-with-shell off'): gdb.execute(c,to_string=True)
hits=int(os.environ['HITS']); sym=os.environ['SYM']; out=open(os.environ['OUT'],'w')
t0=time.time(); last=[0,0]
class B(gdb.Breakpoint):
    def stop(self):
        fs=int(gdb.parse_and_eval('$fs_base')) & (2**64-1)
        m=gdb.selected_inferior().read_memory(fs-5120+0x1370,32).tobytes()
        n=sum(int.from_bytes(m[i:i+8],'little') for i in range(0,32,8))
        last[1]+=1; out.write(f'{last[1]} at {n} since the last {n-last[0]} t {time.time()-t0:.0f}s\n'); out.flush(); last[0]=n
        return last[1]>=hits
class C(gdb.Breakpoint):
    def stop(self):
        fs=int(gdb.parse_and_eval('$fs_base'))&(2**64-1); m=gdb.selected_inferior().read_memory(fs-5120+0x1370,32).tobytes(); n=sum(int.from_bytes(m[i:i+8],'little') for i in range(0,32,8)); out.write(f'measure at {n} t {time.time()-t0:.1f}s since the last {n-last[0]}\n'); out.flush(); return False
for s in os.environ['CSYM'].split(): C(s)
B(sym)
gdb.execute(os.environ.get('HOW','run'),to_string=True)
try: gdb.execute('kill',to_string=True)
except gdb.error: pass
