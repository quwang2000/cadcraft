import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_pos_out.txt"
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
send({type:'info', msg:'base=' + base.toString(16)});

// TDbSymbElevation::ExplodeOrDraw2d 的 this = TEntityBase 子对象，完整对象 = this - 0x18，
// AcDbEntity 子对象 = 完整对象（offset 0）。读 AcDbEntity 子对象字段找「插入基点」绝对坐标。
let n = 0;
Interceptor.attach(base.add(0x34f910), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        if (n >= 4) return;
        const t = this._t;
        const acdb = t.sub(0x18);  // AcDbEntity 子对象
        // dump AcDbEntity 子对象前 0x120 字节的 double，找几十万 mm 的绝对坐标
        const vals = [];
        for (let off = 0; off < 0x120; off += 8) {
            const v = acdb.add(off).readDouble();
            if (v > 1000.0 && v < 1e7) vals.push('+0x'+off.toString(16)+'='+v.toFixed(1));
        }
        send({type:'pos', thisp:t.toString(16), acdb:vals.join(' ')});
        n++;
    }
});
send({type:'ready'});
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
            if t == 'info': log("INFO", p['msg'])
            elif t == 'pos': log(f">>> this=0x{p['thisp']} AcDbEntity字段: {p['acdb']}")
            elif t == 'ready': log("--- ready, 40s: 天正 ZOOM E ---")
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
