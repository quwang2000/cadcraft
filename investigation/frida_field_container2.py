import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_field_container2_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

function readWStr(addr) {
  try { let p = addr.readPointer(); if (!p.isNull()) return p.readUtf16String(200);
    let len = addr.readU16(); if (len>0 && len<200) return addr.add(2).readUtf16String(len); } catch(e){}
  return null;
}

let n = 0;
Interceptor.attach(base.add(0x3a7430), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 5) return;
    if (n++ >= 3) return;
    const h = t.add(0x170).readDouble();
    send({type:'h', msg:'=== MTEXT 字高='+h.toFixed(4)+' 内容='+JSON.stringify(txt.slice(0,15))+' ==='});
    // 字段容器对象在 +0xb8，容器列表在 +0xc0（this+8）。假设 std::vector：[begin][end][cap]
    const begin = t.add(0xc0).readPointer();
    const end = t.add(0xc8).readPointer();
    if (!begin.isNull() && !end.isNull() && end.compare(begin)>0) {
      const cnt = end.sub(begin).toInt32() / 24;  // 假设元素 24 字节（字段名指针+类型+值double）
      send({type:'h', msg:'  容器 begin='+begin.toString(16)+' end='+end.toString(16)+' 元素数≈'+cnt});
      for (let i=0; i<cnt && i<10; i++) {
        const elem = begin.add(i*24);
        const namep = elem.readPointer();
        const ty = elem.add(8).readU32();
        const val = elem.add(16).readDouble();
        let nm = '';
        try { nm = namep.isNull()?'':namep.readUtf16String(20); } catch(e){}
        send({type:'h', msg:'  ['+i+'] name='+nm+' type='+ty+' val='+val.toFixed(4)});
      }
    } else {
      // 可能不是 vector，dump +0xc0 附近
      const b = t.add(0xc0).readByteArray(0x40);
      const u = new Uint8Array(b); let hex=''; for(let i=0;i<u.length;i++) hex += ('0'+u[i].toString(16)).slice(-2)+' ';
      send({type:'h', msg:'  +0xc0: '+hex});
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
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
