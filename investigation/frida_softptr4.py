import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_softptr4_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let hooked = null, n = 0;
Interceptor.attach(base.add(0x4ade60), {
  onEnter(args){
    const filer = args[2];
    if (hooked) return;
    try {
      const vtbl = filer.readPointer();
      const fn = vtbl.add(0x98).readPointer();
      hooked = fn;
      send({type:'h', msg:'readSoftPointerId='+fn.toString(16)});
      Interceptor.attach(fn, {
        onEnter(args2){
          if (n >= 5) return;
          n++;
          const f = args2[0];
          const o = args2[1];
          this.o = o;
          // 位位置 pos40 + 流缓冲区指针（0x08 那个）
          const pos = f.add(0x40).readU32();
          // 找流缓冲区：dump filer 的指针字段
          const ptr08 = f.add(0x08).readPointer();
          const ptr18 = f.add(0x18).readPointer();
          const ptr38 = f.add(0x38).readPointer();
          send({type:'h', msg:'sp#'+n+' pos='+pos+' ptr08='+ptr08.toString(16)+' ptr18='+ptr18.toString(16)+' ptr38='+ptr38.toString(16)});
          // 尝试从各指针读 pos 字节附近的原始字节
          for (const [label, p] of [['p08',ptr08],['p18',ptr18],['p38',ptr38]]) {
            try {
              const base8 = p.add(Math.floor(pos/8));
              const b = base8.readByteArray(16);
              const u = new Uint8Array(b);
              let hex=''; for(let i=0;i<u.length;i++) hex += ('0'+u[i].toString(16)).slice(-2)+' ';
              send({type:'h', msg:'  '+label+'@'+Math.floor(pos/8)+': '+hex});
            } catch(e) {}
          }
        },
        onLeave(ret){ if(this.o){ try{ send({type:'h', msg:'  -> handle='+this.o.readU64().toString(16)}); }catch(e){} } }
      });
    } catch(e){ send({type:'e', msg:String(e)}); }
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
