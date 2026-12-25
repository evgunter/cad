set pagination off
set breakpoint pending on
python
import gdb,time
T0=time.time()
class B(gdb.Breakpoint):
    def __init__(s,l,n): super().__init__(l); s.n=n
    def stop(s): print("T %.2f %s"%(time.time()-T0,s.n)); return False
B("refine.rs:228","branch"); B("refine.rs:234","round"); B("refine.rs:239","fitted"); B("refine.rs:254","limb3-refused"); B("refine.rs:264","limb12-refused"); B("topo::ops::check::run_checks","checks")
end
run
