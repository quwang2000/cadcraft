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

const getColNum  = new NativeFunction(base.add(0x2ae510), 'int',    ['pointer']);
const getRowNum  = new NativeFunction(base.add(0x2aece0), 'int',    ['pointer']);
const getColumn  = new NativeFunction(base.add(0x2ae500), 'pointer',['pointer','int']);
const getRow     = new NativeFunction(base.add(0x2aec00), 'pointer',['pointer','int']);

let hookedReadDouble = false;
let readDoubleCalls = [];
let sheetCount = 0;

// hook TDbSheet::dwgInFields
Interceptor.attach(base.add(0x2b5740), {
    onEnter(args) {
        this.thisp = args[0];
        this.filer = args[1];
        if (!hookedReadDouble) {
            try {
                const vtbl = this.filer.readPointer();
                const rd = vtbl.add(0x188).readPointer();
                send({type:'rdAddr', addr: rd.toString(16)});
                Interceptor.attach(rd, {
                    onLeave(retval) {
                        const v = new Float64Array(this.context.xmm0)[0];
                        readDoubleCalls.push(v);
                    }
                });
                hookedReadDouble = true;
                send({type:'hooked'});
            } catch (e) { send({type:'err', msg:String(e)}); }
        }
    },
    onLeave(retval) {
        // 反序列化完成后读 this 的列宽/行高（内存）
        const t = this.thisp;
        const ncol = getColNum(t), nrow = getRowNum(t);
        const cols = [], rows = [];
        if (ncol > 0 && ncol < 100) {
            for (let c = 0; c < ncol; c++) {
                const cp = getColumn(t, c);
                cols.push(cp.add(0x58).readDouble());
            }
            for (let r = 0; r < nrow && r < 20; r++) {
                const rp = getRow(t, r);
                rows.push(rp.add(0x20).readDouble());
            }
        }
        send({type:'sheet', thisp:t.toString(16), ncol:ncol, nrow:nrow,
              cols:cols, rows:rows,
              ndoubles:readDoubleCalls.length,
              doubles:readDoubleCalls.map(v => Number(v.toFixed(3)))});
        readDoubleCalls = [];
        sheetCount++;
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
            elif t == 'rdAddr': log("filer readDouble @ 0x" + p['addr'])
            elif t == 'hooked': log("hooked filer readDouble")
            elif t == 'sheet':
                log(f"=== SHEET this=0x{p['thisp']} {p['ncol']}列x{p['nrow']}行 ===")
                log(f"  列宽(+0x58): " + " | ".join(f"{c:.3f}" for c in p['cols']))
                log(f"  行高(+0x20): " + " | ".join(f"{r:.3f}" for r in p['rows']))
                log(f"  main流 readDouble 读了 {p['ndoubles']} 个:")
                log(f"    " + " | ".join(str(d) for d in p['doubles']))
            elif t == 'err': log("ERR", p['msg'])
            elif t == 'ready': log("--- ready. 请在天正里【关闭并重新打开】图纸触发 dwgInFields ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))
    script.on('message', on_message)
    script.load()
    log("loaded, 120s 窗口（需要重开图纸）...")
    for i in range(24):
        time.sleep(5)
        if i % 4 == 3: log(f"  ...{(i+1)*5}s")
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
