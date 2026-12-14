import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_softptr2_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let n = 0;
// TDReadItem(SoftPointerId) 入口：r8=filer, r9=out(handle输出)
// 它是 jmp [rax+0x98]，用 Interceptor.attach 在入口读 filer 状态
Interceptor.attach(base.add(0x4ade60), {
  onEnter(args){
    const filer = args[2];  // r8 = filer
    const out = args[3];    // r9 = out
    this.out = out;
    this.filer = filer;
    if (n >= 6) return;
    n++;
    // filer vtable 0x98 函数地址
    try {
      const vtbl = filer.readPointer();
      const fn98 = vtbl.add(0x98).readPointer();
      send({type:'h', msg:'softptr#'+n+' filer='+filer.toString(16)+' vtable98='+fn98.toString(16)});
      // filer 前 0x60 字节 dump（找位位置/流指针）
      const b = filer.readByteArray(0x60);
      const u = new Uint8Array(b);
      let hex=''; for(let i=0;i<u.length;i++) hex += ('0'+u[i].toString(16)).slice(-2)+' ';
      send({type:'h', msg:'  filer头字节: '+hex});
    } catch(e) { send({type:'e', msg:String(e)}); }
  },
  onLeave(retval){
    // jmp 尾调用，onLeave 可能不触发；若触发读 out handle 值
    if (this.out) {
      try { send({type:'h', msg:'  handle值='+this.out.readU64().toString(16)}); } catch(e) {}
    }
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
            elif t=='r': log("--- READY, 请【重开图纸】触发 dwgInFields ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
