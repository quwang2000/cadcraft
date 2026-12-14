import frida, io, time
OUT = r"E:\my soft\CADCraft\investigation\frida_dwgin2_out.txt"
buf = io.StringIO()
def log(*a):
    s = " ".join(str(x) for x in a); print(s); buf.write(s+"\n")
def flush():
    with open(OUT,"w",encoding="utf-8") as f: f.write(buf.getvalue())

JS = r"""
'use strict';
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base='+base.toString(16)});

// dwgInFields this = 完整对象。软指针列表 TEntityBase 在 +0x18，其 +0x20/+0x60 → 完整+0x38/+0x78
function dumpSP(t) {
  const begin = t.add(0x38).readPointer();
  const end = t.add(0x40).readPointer();
  let hs = [];
  try { if (!begin.isNull() && !end.isNull() && end.compare(begin)>0) {
    const cnt = end.sub(begin).toInt32()/8;
    for (let i=0;i<cnt&&i<12;i++) hs.push(begin.add(i*8).readU64().toString(16));
  }} catch(e){}
  return hs;
}
let nDim=0, nM=0;
// TDbDimension2::dwgInFields
Interceptor.attach(base.add(0x28e060), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    if (nDim++ >= 3) return;
    const t = this._t;
    const x = t.add(0x150).readDouble();
    const y = t.add(0x158).readDouble();
    const z = t.add(0x160).readDouble();
    send({type:'d', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), z:z.toFixed(1), sp:dumpSP(t).join(' ')});
  }
});
// TDbMText::dwgInFields
Interceptor.attach(base.add(0x3a7430), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    if (nM++ >= 6) return;
    const t = this._t;
    const x = t.add(0x150).readDouble();
    const y = t.add(0x158).readDouble();
    const h = t.add(0x170).readDouble();   // 字高
    const rot = t.add(0x178).readDouble(); // 旋转
    const pw = t.add(0x1a0).readDouble();  // 页宽
    const align = t.add(0x188).readU32();  // 对齐
    send({type:'m', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), h:h.toFixed(3), rot:rot.toFixed(4), pw:pw.toFixed(3), align:align, sp:dumpSP(t).join(' ')});
  }
});
send({type:'r'});
"""

def main():
    pid = 4696
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, str(e)); flush(); return
    sc = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO", p['msg'])
            elif t=='d': log(f"[DIM2] this=0x{p['thisp']} pos=({p['x']},{p['y']},{p['z']}) 软指针={p['sp']}")
            elif t=='m': log(f"[MTEXT] this=0x{p['thisp']} pos=({p['x']},{p['y']}) h={p['h']} rot={p['rot']} 页宽={p['pw']} 对齐={p['align']} 软指针={p['sp']}")
            elif t=='r': log("--- ready, 90s: 请在天正【关闭图纸再重新打开】触发 dwgInFields ---")
        elif msg.get('type')=='error': log("ERR", msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("loaded, 90s window（需重开图纸）...")
    for i in range(8): time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ==="); flush()

if __name__ == "__main__":
    main()
