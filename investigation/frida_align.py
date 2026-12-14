import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_align_out.txt"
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

// Align2Base(TextAlignment, Point3d, Point3d) -> Point3d：对齐参考点 → 插入点
// Base2Align：插入点 → 对齐参考点
function hookAlign(rva, name) {
    const addr = base.add(rva);
    Interceptor.attach(addr, {
        onEnter(args) {
            this._n = name;
            // 参数：rcx=对齐码(int)，rdx/r8/r9 或栈传 Point3d（按值）
            this._rcx = args[0].toInt32();
            this._rdx = args[1]; this._r8 = args[2]; this._r9 = args[3];
            // 读可能的 Point3d（rdx/r8 指向的 double，或 xmm 寄存器）
            this._rdx_d = new Float64Array(this.context.xmm0)[0];
            this._xmm1 = new Float64Array(this.context.xmm1)[0];
            this._xmm2 = new Float64Array(this.context.xmm2)[0];
            this._xmm3 = new Float64Array(this.context.xmm3)[0];
        },
        onLeave(retval) {
            // 返回值 Point3d：sret 在 rdx 指向的内存，或 xmm0/xmm1/xmm2
            const r0 = new Float64Array(this.context.xmm0)[0];
            const r1 = new Float64Array(this.context.xmm1)[0];
            const r2 = new Float64Array(this.context.xmm2)[0];
            send({type:'align', name:this._n, align:this._rcx,
                  xmm0:this._rdx_d, xmm1:this._xmm1, xmm2:this._xmm2, xmm3:this._xmm3,
                  ret0:r0, ret1:r1, ret2:r2});
        }
    });
}
hookAlign(0x4db460, 'Align2Base');
hookAlign(0x4db6c0, 'Base2Align');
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
            elif t == 'align':
                n += 1
                if n <= 30:
                    log(f"[{n}] {p['name']} 对齐码={p['align']} | 入参 xmm0={p['xmm0']:.3f} xmm1={p['xmm1']:.3f} xmm2={p['xmm2']:.3f} xmm3={p['xmm3']:.3f} | 返回 xmm0={p['ret0']:.3f} xmm1={p['ret1']:.3f} xmm2={p['ret2']:.3f}")
            elif t == 'ready': log("--- ready, 60s: 天正 ZOOM E ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    log("loaded, 60s window...")
    for i in range(12):
        time.sleep(5)
    try: s.detach()
    except Exception: pass
    log(f"=== done, {n} calls ===")
    flush()

if __name__ == "__main__":
    main()
