import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_composing2_out.txt"
buf = io.StringIO()

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s); buf.write(s + "\n")

def flush():
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(buf.getvalue())

JS = r"""
'use strict';
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase() === 'tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base=' + base.toString(16)});

// hook TDbSymbComposing::dwgInFields，读 this 完整字段找「插入基点」绝对坐标（几十万 mm）
let n = 0;
Interceptor.attach(base.add(0x37fdb0), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        if (n >= 3) return;
        const t = this._t;
        // TEntityBase 子对象 = this+0x18（TDbSymbComposing 多重继承）
        const te = t.add(0x18);
        // dump this 和 te 前 0x300 字节的 double，找几十万 mm 的绝对坐标
        const big = [];
        const small = [];
        for (const [label, obj] of [['this', t], ['te', te]]) {
            for (let off = 0; off < 0x300; off += 8) {
                const v = obj.add(off).readDouble();
                if (Number.isFinite(v)) {
                    if (v > 1000.0 && v < 1e7) big.push(label+'+0x'+off.toString(16)+'='+v.toFixed(0));
                    else if (v > 0.1 && v < 1000.0) small.push(label+'+0x'+off.toString(16)+'='+v.toFixed(1));
                }
            }
        }
        send({type:'p', thisp:t.toString(16),
              big: big.join(' '),
              small: small.join(' ')});
        n++;
    }
});
send({type:'r'});
"""

def main():
    pid = 23580
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e); flush(); return
    script = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']; t = p.get('type')
            if t == 'i': log("INFO", p['msg'])
            elif t == 'p':
                log(f">>> this=0x{p['thisp']}")
                log(f"  大数(>1000): {p['big']}")
                log(f"  小数(0.1~1000): {p['small']}")
            elif t == 'r': log("--- ready, 60s: 请在天正【重开图纸】触发 dwgInFields ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    log("loaded, 60s window（需重开图纸）...")
    for i in range(12):
        time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
