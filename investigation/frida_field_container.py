import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_field_container_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

function readWStr(addr) {
  try {
    let p = addr.readPointer();
    if (!p.isNull()) { return p.readUtf16String(200); }
    let len = addr.readU16();
    if (len > 0 && len < 200) { return addr.add(2).readUtf16String(len); }
  } catch(e) {}
  return null;
}

let n = 0;
Interceptor.attach(base.add(0x3a7430), {  // TDbMText::dwgInFields
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;  // 完整对象
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 5) return;
    if (n++ >= 3) return;
    const h = t.add(0x170).readDouble();
    // 字段容器 = TEntityBase(+0x18) 的 +0xa0 → 完整对象 +0xb8
    const fc = t.add(0xb8);
    // TEntityFields 结构：可能是 map/列表，dump 前 0x80 字节
    const b = fc.readByteArray(0x80);
    const u = new Uint8Array(b);
    let hex=''; for(let i=0;i<u.length;i++) hex += ('0'+u[i].toString(16)).slice(-2)+' ';
    send({type:'h', msg:'=== MTEXT 字高='+h.toFixed(4)+' 内容='+JSON.stringify(txt.slice(0,20))+' ==='});
    send({type:'h', msg:'  字段容器(+0xb8)头: '+hex});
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
