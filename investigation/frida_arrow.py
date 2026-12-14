import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_arrow_out.txt"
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

// hook TDbSymbArrow::ExplodeOrDraw2d，读 this 字段找「插入基点」绝对坐标
let n = 0;
Interceptor.attach(base.add(0x346610), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        if (n >= 3) return;
        const t = this._t;
        // 扫 this 前 0x500 字节，找几十万 mm 的 double（绝对坐标）
        const big = [];
        for (let off = -0x100; off < 0x500; off += 8) {
            const v = t.add(off).readDouble();
            if (Number.isFinite(v) && v > 1000.0 && v < 1e7) {
                big.push((off>=0?'+':'')+'0x'+off.toString(16)+'='+v.toFixed(0));
            }
        }
        send({type:'p', thisp:t.toString(16), big:big.join(' ')});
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
            elif t == 'p': log(f">>> this=0x{p['thisp']} 大数: {p['big']}")
            elif t == 'r': log("--- ready, 40s: 天正 ZOOM E 触发渲染 ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    log("loaded, 90s window...")
    for i in range(18):
        time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
