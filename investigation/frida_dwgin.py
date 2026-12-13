import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_dwgin_out.txt"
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

// hook TDbSheet::dwgInFields，读 filer 指针（args[1]），再 hook filer 的 readDouble
const dwgIn = base.add(0x2b5740);
let hooked = false;
let calls = [];

Interceptor.attach(dwgIn, {
    onEnter(args) {
        this.thisp = args[0];
        this.filer = args[1];
        // 只在第一次（或每次）hook filer 的 readDouble vtable 槽 0x188
        if (!hooked) {
            try {
                const vtbl = this.filer.readPointer();
                const readDouble = vtbl.add(0x188).readPointer();
                send({type:'vtable', readDouble: readDouble.toString(16)});
                Interceptor.attach(readDouble, {
                    onEnter(a) { this.f = a[0]; },
                    onLeave(retval) {
                        const v = new Float64Array(this.context.xmm0)[0];
                        calls.push(v);
                    }
                });
                hooked = true;
                send({type:'hookedReadDouble'});
            } catch (e) {
                send({type:'err', msg:String(e)});
            }
        }
    },
    onLeave(retval) {
        send({type:'dwgInDone', thisp:this.thisp.toString(16), ndoubles:calls.length,
              values: calls.map(v => Number(v.toFixed(4)))});
        calls = [];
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
            elif t == 'vtable': log("filer readDouble @ 0x" + p['readDouble'])
            elif t == 'hookedReadDouble': log("hooked filer readDouble")
            elif t == 'dwgInDone':
                log(f">>> dwgInFields 完成 this=0x{p['thisp']} 读了 {p['ndoubles']} 个 double:")
                log("   " + " | ".join(str(v) for v in p['values']))
            elif t == 'err': log("ERR", p['msg'])
            elif t == 'ready': log("--- ready, 90s 窗口: 关闭并重开图纸触发 dwgInFields ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))
    script.on('message', on_message)
    script.load()
    log("loaded, 90s window. 请在天正里重新打开图纸（或 REGEN）触发反序列化...")
    for i in range(18):
        time.sleep(5)
        if i % 3 == 2: log(f"  ...{(i+1)*5}s")
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
