import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_height_scale_out.txt"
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
    if (!p.isNull()) return p.readUtf16String(200);
    let len = addr.readU16();
    if (len > 0 && len < 200) return addr.add(2).readUtf16String(len);
  } catch(e) {}
  return null;
}

let n = 0;
// TDbMText::dwgInFields，this = 完整对象
Interceptor.attach(base.add(0x3a7430), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 2) return;
    if (n++ >= 30) return;
    const s20 = t.add(0x20).readDouble();    // 固定字段1 = 图元比例因子候选
    const s28 = t.add(0x28).readDouble();    // 固定字段2
    const h   = t.add(0x170).readDouble();   // 字高
    const w   = t.add(0x148).readDouble();   // 高宽比
    const pw  = t.add(0x1a0).readDouble();   // 页宽
    const ls  = t.add(0x1a8).readDouble();   // 行距
    const product = h * s20;                 // 渲染字高候选
    send({type:'h', msg:'=== ' + JSON.stringify(txt.slice(0,20)) + ' ==='});
    send({type:'h', msg:'  +0x20=' + s20.toFixed(6) + '  +0x28=' + s28.toFixed(6) + '  +0x170(字高)=' + h.toFixed(6) + '  +0x148=' + w.toFixed(4)});
    send({type:'h', msg:'  字高x+0x20=' + product.toFixed(6) + '  页宽=' + pw.toFixed(4) + '  行距=' + ls.toFixed(4) + '  行距/字高=' + (h===0?0:ls/h).toFixed(4)});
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
            elif t=='r': log("--- READY, 请【重开图纸】触发 dwgInFields ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
