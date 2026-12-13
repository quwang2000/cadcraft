import frida, sys, io

OUT = r"E:\my soft\CADCraft\investigation\frida_enum_out.txt"
buf = io.StringIO()

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s)
    buf.write(s + "\n")

def flush():
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(buf.getvalue())

JS = r"""
'use strict';
const mods = Process.enumerateModules();
const tzmods = mods.filter(m => /tch|kernal|pipe|tangent/i.test(m.name));
send({type:'mods', mods: tzmods.map(m => ({name:m.name, base:m.base.toString(16), size:m.size, path:m.path}))});

const kernal = tzmods.find(m => m.name.toLowerCase() === 'tch_kernal.arx')
            || tzmods.find(m => /kernal/i.test(m.name));
if (kernal) {
    send({type:'kernal', name:kernal.name, base:kernal.base.toString(16), size:kernal.size});
    try {
        const exps = kernal.enumerateExports();
        send({type:'expcount', n: exps.length});
        const keys = ['column','row','sheet','showextents','alignment','elevation',
                      'gridstyle','divider','getalign','setalign','width','height'];
        const hits = exps.filter(e => keys.some(k => e.name.toLowerCase().includes(k)));
        send({type:'exphits', n: hits.length});
        for (const e of hits) {
            send({type:'exp', name:e.name, addr:e.address.toString(16), rva:e.address.sub(kernal.base).toString(16)});
        }
    } catch (err) {
        send({type:'experr', msg: String(err)});
    }
} else {
    send({type:'nokernal'});
}
send({type:'done'});
"""

def main():
    pid = 31104
    try:
        s = frida.attach(pid)
        log("attached pid", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e)
        flush()
        return

    script = s.create_script(JS)

    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']
            t = p.get('type')
            if t == 'mods':
                for m in p['mods']:
                    log(f"TZ-MODULE {m['name']} base=0x{m['base']} size=0x{m['size']}")
                    log(f"          path={m['path']}")
            elif t == 'kernal':
                log(f"=== KERNAL {p['name']} base=0x{p['base']} size=0x{p['size']} ===")
            elif t == 'expcount':
                log("kernal total exports:", p['n'])
            elif t == 'exphits':
                log("matching exports:", p['n'])
            elif t == 'exp':
                log(f"EXP {p['name']} @ 0x{p['addr']} (rva 0x{p['rva']})")
            elif t == 'experr':
                log("EXPORT ENUM FAILED:", p['msg'])
            elif t == 'nokernal':
                log("!! tch_kernal.arx 未找到")
            elif t == 'done':
                log("--- done ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))

    script.on('message', on_message)
    script.load()

    # 等待所有 send 消息处理完
    import time
    time.sleep(2)
    try:
        s.detach()
    except Exception:
        pass
    flush()

if __name__ == "__main__":
    main()
