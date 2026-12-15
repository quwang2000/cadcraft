import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_tdread_args_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let n = 0;
// TDReadDouble（version rcx, flag rdx, filer r8, out r9）
Interceptor.attach(base.add(0x4ad4a0), {
  onEnter(args){
    this.version = args[0].toInt32();
    this.flag = args[1].toInt32();
    this.out = args[3];
  },
  onLeave(retval){
    if (n++ >= 60) return;
    let v = -999;
    try { v = this.out.readDouble(); } catch(e) {}
    send({type:'h', msg:'TDReadDouble ver=' + this.version + ' flag=' + this.flag
      + ' 值=' + v.toFixed(4)});
  }
});
send({type:'r'});
"""

def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def onm(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO "+p['msg'])
            elif t=='h': log(p['msg'])
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
