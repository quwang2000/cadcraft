import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_align2_out.txt"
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

// Align2Base(TextAlignment, Point3d, Point3d) -> Point3d (sret)
// MSVC x64: rcx=sret指针, edx=TextAlignment(枚举), r8/r9=Point3d引用, xmm0-3=浮点
function hookAlign(rva, name) {
    Interceptor.attach(base.add(rva), {
        onEnter(args) {
            this._n = name;
            this._sret = args[0];
            this._align = args[1].toInt32();
            this._r8 = args[2]; this._r9 = args[3];
            this._xmm0 = new Float64Array(this.context.xmm0)[0];
            this._xmm1 = new Float64Array(this.context.xmm1)[0];
            this._xmm2 = new Float64Array(this.context.xmm2)[0];
            this._xmm3 = new Float64Array(this.context.xmm3)[0];
            this._r8d = args[2].readDouble();
        },
        onLeave(retval) {
            const sx = this._sret.readDouble();
            const sy = this._sret.add(8).readDouble();
            const sz = this._sret.add(16).readDouble();
            send({type:'a', name:this._n, align:this._align,
                  xmm0:this._xmm0, xmm1:this._xmm1, xmm2:this._xmm2, xmm3:this._xmm3,
                  r8d:this._r8d,
                  out:(sx.toFixed(1))+','+(sy.toFixed(1))+','+(sz.toFixed(1))});
        }
    });
}
hookAlign(0x4db460, 'Align2Base');
send({type:'ready'});
"""

def main():
    pid = 23580
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e); flush(); return
    script = s.create_script(JS)
    n = 0
    def on_message(msg, data):
        nonlocal n
        if msg.get('type') == 'send':
            p = msg['payload']; t = p.get('type')
            if t == 'info': log("INFO", p['msg'])
            elif t == 'a':
                n += 1
                if n <= 40:
                    log(f"[{n}] {p['name']} align={p['align']} | xmm0={p['xmm0']:.2f} xmm1={p['xmm1']:.2f} xmm2={p['xmm2']:.2f} xmm3={p['xmm3']:.2f} r8d={p['r8d']:.2f} | out=({p['out']})")
            elif t == 'ready': log("--- ready, 40s: 天正 ZOOM E ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    log("loaded, 40s window...")
    for i in range(8):
        time.sleep(5)
    try: s.detach()
    except Exception: pass
    log(f"=== done, {n} ===")
    flush()

if __name__ == "__main__":
    main()
