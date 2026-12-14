import frida, io, time
OUT = r"E:\my soft\CADCraft\investigation\frida_softptr_out.txt"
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

// TDbDimension2::dwgInFields onLeave：this=完整对象
// 读位置点 this+0x150 + 软指针列表 this+0x20(begin)/+0x28(end)
let n = 0;
Interceptor.attach(base.add(0x28e060), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    if (n >= 3) return;
    const t = this._t;
    const x = t.add(0x150).readDouble();
    const y = t.add(0x158).readDouble();
    const z = t.add(0x160).readDouble();
    // 软指针列表 TDPtrList: begin@+0x20, end@+0x28，元素 8 字节 handle
    const begin = t.add(0x20).readPointer();
    const end = t.add(0x28).readPointer();
    let handles = [];
    try {
      if (!begin.isNull() && !end.isNull()) {
        const cnt = end.sub(begin).toInt32() / 8;
        for (let i = 0; i < cnt; i++) {
          handles.push(begin.add(i*8).readU64().toString(16));
        }
      }
    } catch(e) {}
    send({type:'p', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), z:z.toFixed(1),
          sp1_cnt: handles.length, sp1: handles.slice(0,12).join(' ')});
    n++;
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
            elif t=='p': log(f">>> this=0x{p['thisp']} pos=({p['x']},{p['y']},{p['z']}) 软指针[{p['sp1_cnt']}]={p['sp1']}")
            elif t=='r': log("--- ready, 60s: 请在天正【重开图纸】触发 dwgInFields ---")
        elif msg.get('type')=='error': log("ERR", msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("loaded, 60s window（需重开图纸）...")
    for i in range(12): time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ==="); flush()

if __name__ == "__main__":
    main()
