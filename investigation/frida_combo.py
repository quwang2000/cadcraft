import frida, io, time
OUT = r"E:\my soft\CADCraft\investigation\frida_combo_out.txt"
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

// ExplodeOrDraw2d this = TEntityBase 子对象（=完整对象+0x18）
function dumpSP(t, label) {
  const begin = t.add(0x20).readPointer();
  const end = t.add(0x28).readPointer();
  let hs = [];
  try {
    if (!begin.isNull() && !end.isNull() && end.compare(begin) > 0) {
      const cnt = end.sub(begin).toInt32() / 8;
      for (let i = 0; i < cnt && i < 10; i++) hs.push(begin.add(i*8).readU64().toString(16));
    }
  } catch(e) {}
  send({type:'p', label, thisp:t.toString(16), spcnt:hs.length, sp:hs.join(' ')});
}

let nDim = 0, nMText = 0;
// TDbDimension2::ExplodeOrDraw2d
Interceptor.attach(base.add(0x278460), {
  onEnter(args){
    if (nDim++ >= 5) return;
    const t = args[0];
    // 位置点(完整+0x150) = this+0x138；软指针列表(TEntityBase+0x20) = this+0x20
    const x = t.add(0x138).readDouble();
    const y = t.add(0x140).readDouble();
    const z = t.add(0x148).readDouble();
    const begin = t.add(0x20).readPointer();
    const end = t.add(0x28).readPointer();
    let hs = [];
    try { if (!begin.isNull() && !end.isNull() && end.compare(begin)>0) {
      const cnt = end.sub(begin).toInt32()/8;
      for (let i=0;i<cnt&&i<10;i++) hs.push(begin.add(i*8).readU64().toString(16));
    }} catch(e){}
    send({type:'d', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), z:z.toFixed(1), spcnt:hs.length, sp:hs.join(' ')});
  }
});
// TDbMText::ExplodeOrDraw2d
Interceptor.attach(base.add(0x39b530), {
  onEnter(args){
    if (nMText++ >= 8) return;
    const t = args[0];
    // 完整对象 = this-0x18；字高+0x170=this+0x158，页宽+0x1a0=this+0x188，旋转+0x178=this+0x160
    const x = t.add(0x138).readDouble();
    const y = t.add(0x140).readDouble();
    const h = t.add(0x158).readDouble();   // 字高
    const rot = t.add(0x160).readDouble(); // 旋转
    const pw = t.add(0x188).readDouble();  // 页宽
    const align = t.add(0x170).readU32();  // 对齐(完整+0x188)
    send({type:'m', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), h:h.toFixed(3), rot:rot.toFixed(4), pw:pw.toFixed(3), align:align});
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
            elif t=='d': log(f"[DIM2] this=0x{p['thisp']} pos=({p['x']},{p['y']},{p['z']}) 软指针[{p['spcnt']}]={p['sp']}")
            elif t=='m': log(f"[MTEXT] this=0x{p['thisp']} pos=({p['x']},{p['y']}) h={p['h']} rot={p['rot']} 页宽={p['pw']} 对齐={p['align']}")
            elif t=='r': log("--- ready, 60s: 请在天正 ZOOM E / REGEN 触发渲染 ---")
        elif msg.get('type')=='error': log("ERR", msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("loaded, 60s window...")
    for i in range(6): time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ==="); flush()

if __name__ == "__main__":
    main()
