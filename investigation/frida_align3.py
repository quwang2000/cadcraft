import frida, io

OUT = r"E:\my soft\CADCraft\investigation\frida_align3_out.txt"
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
// 尝试多种调用约定：sret指针 + 枚举 + 2×Point3d(按值/引用)
// NativeFunction: 'void' 返回(sret), args: [pointer sret, int align, pointer pt1, pointer pt2]
const align2base = new NativeFunction(base.add(0x4db460), 'void', ['pointer','int','pointer','pointer']);

function test(align, ptX, ptY, w) {
    const sret = Memory.alloc(24);
    const pt1 = Memory.alloc(24); pt1.writeDouble(ptX); pt1.add(8).writeDouble(ptY); pt1.add(16).writeDouble(0);
    const pt2 = Memory.alloc(24); pt2.writeDouble(w); pt2.add(8).writeDouble(0); pt2.add(16).writeDouble(0);
    try {
        align2base(sret, align, pt1, pt2);
        const rx = sret.readDouble(), ry = sret.add(8).readDouble(), rz = sret.add(16).readDouble();
        send({type:'t', align:align, ptX:ptX, ptY:ptY, w:w, rx:rx, ry:ry, rz:rz});
    } catch (e) {
        send({type:'err', align:align, msg:String(e)});
    }
}

// 测试各对齐码 + 宽度组合
for (const a of [10, 11, 12, 14, 0, 1, 2, 4, 5, 7, 8, 13]) {
    test(a, 1000.0, 2000.0, 300.0);
}
send({type:'done'});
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
            elif t == 't':
                log(f"align={p['align']} pt=({p['ptX']},{p['ptY']}) w={p['w']} -> out=({p['rx']:.2f},{p['ry']:.2f},{p['rz']:.2f})  偏移=({p['rx']-p['ptX']:.2f},{p['ry']-p['ptY']:.2f})")
            elif t == 'err': log(f"align={p['align']} ERR {p['msg']}")
            elif t == 'done': log("=== done ===")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    import time; time.sleep(2)
    try: s.detach()
    except Exception: pass
    flush()

if __name__ == "__main__":
    main()
