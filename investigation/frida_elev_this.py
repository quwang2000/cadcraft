import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_elev_this_out.txt"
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

// TDbSymbElevation 的 vtable（导出符号的 rva）
const vtblEntity = base.add(0x705840);   // AcDbEntity 子对象
const vtblTEnt   = base.add(0x705de8);   // TEntityBase 子对象

let n = 0;
Interceptor.attach(base.add(0x34f910), {  // ExplodeOrDraw2d@TDbSymbElevation
    onEnter(args) {
        this.thisp = args[0];
    },
    onLeave(retval) {
        if (n >= 8) return;
        const t = this.thisp;
        const v = t.readPointer();
        send({type:'vtbl', thisp:t.toString(16), vtable:v.toString(16),
              isEntity: v.equals(vtblEntity), isTEnt: v.equals(vtblTEnt)});
        // 在 this 前后 ±0x40 找 vtable（完整对象/其他子对象）
        for (let off = -0x40; off <= 0x40; off += 8) {
            const p = t.add(off);
            try {
                const pv = p.readPointer();
                if (pv.equals(vtblEntity) || pv.equals(vtblTEnt)) {
                    send({type:'subobj', off:off, vtable:pv.toString(16)});
                }
            } catch (e) {}
        }
        // 读 this 附近关键 offset 的 double（找基线/顶点/引线合理值）
        const dbl = (o) => { try { return t.add(o).readDouble(); } catch(e) { return NaN; } };
        const offsets = [0x170, 0x178, 0x180, 0x188, 0x190, 0x198, 0x1a0, 0x1a8, 0x1b0, 0x1b8, 0x1c0, 0x1c8];
        const vals = offsets.map(o => dbl(o));
        send({type:'fields', thisp:t.toString(16), vals:vals, offsets:offsets});
        n++;
    }
});
send({type:'ready'});
"""

def main():
    pid = 31104
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e); flush(); return
    script = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']; t = p.get('type')
            if t == 'info': log("INFO", p['msg'])
            elif t == 'vtbl':
                log(f">>> this=0x{p['thisp']} vtable=0x{p['vtable']} isAcDbEntity={p['isEntity']} isTEntityBase={p['isTEnt']}")
            elif t == 'subobj':
                log(f"    子对象 vtable @ off={p['off']:+d} (0x{p['vtable']})")
            elif t == 'fields':
                log(f"    字段 this=0x{p['thisp']}:")
                for off, v in zip(p['offsets'], p['vals']):
                    log(f"      +0x{off:x} = {v:.4f}")
            elif t == 'ready': log("--- ready, 90s: 天正 ZOOM E ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))
    script.on('message', on_message)
    script.load()
    log("loaded, 90s window...")
    for i in range(18):
        time.sleep(5)
        if i % 3 == 2: log(f"  ...{(i+1)*5}s")
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
