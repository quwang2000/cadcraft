import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_softptr3_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let hooked = null;
let n = 0;
// 先 hook TDReadItem(SoftPointerId)，动态拿 readSoftPointerId 地址再 hook 它
Interceptor.attach(base.add(0x4ade60), {
  onEnter(args){
    const filer = args[2];  // r8
    const out = args[3];    // r9
    if (hooked) return;
    try {
      const vtbl = filer.readPointer();
      const fn = vtbl.add(0x98).readPointer();
      hooked = fn;
      send({type:'h', msg:'readSoftPointerId = '+fn.toString(16)});
      Interceptor.attach(fn, {
        onEnter(args2){
          if (n >= 8) return;
          n++;
          const f = args2[0];   // filer (rcx)
          const o = args2[1];   // out (rdx)
          this.o = o;
          this.f = f;
          // 位位置候选：+0x40（之前看到 54）
          const pos40 = f.add(0x40).readU32();
          const pos28 = f.add(0x28).readU32();
          const pos50 = f.add(0x50).readU32();
          send({type:'h', msg:'sp#'+n+' pos40='+pos40+' pos28='+pos28+' pos50='+pos50+' out='+o.toString(16)});
        },
        onLeave(ret){
          if (this.o) {
            try { send({type:'h', msg:'  -> handle='+this.o.readU64().toString(16)}); } catch(e){}
          }
        }
      });
    } catch(e) { send({type:'e', msg:String(e)}); }
  }
});
send({type:'r'});
"""
def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 22504
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def onm(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO "+p['msg'])
            elif t=='h': log(p['msg'])
            elif t=='e': log("ERR "+p['msg'])
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
