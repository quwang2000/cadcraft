import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_sheet_out.txt"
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
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase() === 'tch_kernal.arx');
const base = kernal.base;
send({type:'info', msg:'base=' + base.toString(16)});

const getColNum  = new NativeFunction(base.add(0x2ae510), 'int',    ['pointer']);
const getRowNum  = new NativeFunction(base.add(0x2aece0), 'int',    ['pointer']);
const getColWidth= new NativeFunction(base.add(0x2ae5d0), 'double', ['pointer','int']);
const getRowHeight=new NativeFunction(base.add(0x2aec20), 'double', ['pointer','int']);
const getLocation= new NativeFunction(base.add(0x2ae930), 'void',   ['pointer','pointer']);
const getRotation= new NativeFunction(base.add(0x1e53f0), 'double', ['pointer']);

let dumpedThis = new Set();
function dumpSheet(thisp, tag) {
    try {
        if (dumpedThis.has(thisp.toString())) return;
        dumpedThis.add(thisp.toString());
        const ncol = getColNum(thisp);
        const nrow = getRowNum(thisp);
        if (ncol < 0 || ncol > 100 || nrow < 0 || nrow > 200) {
            send({type:'badsheet', tag:tag, thisp:thisp.toString(16), ncol:ncol, nrow:nrow});
            return;
        }
        send({type:'sheet', tag:tag, thisp:thisp.toString(16), ncol:ncol, nrow:nrow});
        const cols = [], cum = [];
        let acc = 0;
        for (let c = 0; c < ncol; c++) {
            const w = getColWidth(thisp, c);
            cols.push(w); acc += w; cum.push(acc);
        }
        send({type:'colwidths', thisp:thisp.toString(16), widths:cols, cum:cum});
        const rows = [];
        for (let r = 0; r < nrow; r++) {
            rows.push(getRowHeight(thisp, r));
        }
        send({type:'rowheights', thisp:thisp.toString(16), heights:rows});
        const loc = Memory.alloc(24);
        getLocation(thisp, loc);
        send({type:'location', thisp:thisp.toString(16),
              x:loc.readDouble(), y:loc.add(8).readDouble(), z:loc.add(16).readDouble(),
              rot:getRotation(thisp)});
    } catch (e) {
        send({type:'dumpErr', msg:String(e), stack:e.stack});
    }
}

// 渲染总入口：onEnter 抓 this，onLeave 主动遍历
try {
    Interceptor.attach(base.add(0x2ad910), {
        onEnter(args) { this._t = args[0]; },
        onLeave(retval) { send({type:'rendered', thisp:this._t.toString(16)}); dumpSheet(this._t, 'explode'); }
    });
    send({type:'hooked', name:'ExplodeOrDraw2d'});
} catch (e) { send({type:'hookerr', name:'ExplodeOrDraw2d', msg:String(e)}); }

// 兜底：GetColumnNum 被调用即主动遍历（onEnter 保存 this）
try {
    Interceptor.attach(base.add(0x2ae510), {
        onEnter(args) { this._t = args[0]; },
        onLeave(retval) { dumpSheet(this._t, 'getcolnum'); }
    });
    send({type:'hooked', name:'GetColumnNum-passive'});
} catch (e) { send({type:'hookerr', name:'GetColumnNum-passive', msg:String(e)}); }
try {
    Interceptor.attach(base.add(0x2aece0), {
        onEnter(args) { this._t = args[0]; },
        onLeave(retval) { dumpSheet(this._t, 'getrownum'); }
    });
    send({type:'hooked', name:'GetRowNum-passive'});
} catch (e) { send({type:'hookerr', name:'GetRowNum-passive', msg:String(e)}); }

// 被动记录 getter（正确记录参数：跳过 args[0]=this）
const seen = {};
function mark(k) { if (seen[k]) return false; seen[k]=1; return true; }
function passive(rva, name, argN, isDbl) {
    try {
        Interceptor.attach(base.add(rva), {
            onEnter(args) {
                this._n = name; this._t = args[0]; this._a = [];
                for (let i=1;i<=argN;i++) this._a.push(args[i].toInt32());
            },
            onLeave(retval) {
                const k = this._n+'|'+this._t+'|'+this._a.join(',');
                if (!mark(k)) return;
                const v = isDbl ? new Float64Array(this.context.xmm0)[0] : retval.toInt32();
                send({type:'call', name:this._n, thisp:this._t.toString(16), args:this._a, ret:v, isDbl:isDbl});
            }
        });
        send({type:'hooked', name:name});
    } catch(e) { send({type:'hookerr', name:name, msg:String(e)}); }
}
passive(0x2ae5d0, 'GetColumnWidth', 1, true);
passive(0x2aec20, 'GetRowHeight', 1, true);
passive(0x2ae620, 'GetColumnsWidth', 2, true);
passive(0x2aedb0, 'GetRowsHeight', 2, true);
passive(0x2adfd0, 'GetCellHorMode', 2, false);
passive(0x2ae400, 'GetCellVerMode', 2, false);
passive(0x2ae320, 'GetCellTextHeight', 3, true);
passive(0x2ae0b0, 'GetCellPoint', 2, false);

send({type:'ready'});
"""

def main():
    pid = 31104
    try:
        s = frida.attach(pid)
        log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e)
        flush()
        return

    script = s.create_script(JS)
    calls = 0

    def on_message(msg, data):
        nonlocal calls
        if msg.get('type') == 'send':
            p = msg['payload']
            t = p.get('type')
            if t == 'info': log("INFO", p['msg'])
            elif t == 'hooked': log(f"hooked {p['name']}")
            elif t == 'hookerr': log(f"HOOK FAIL {p['name']}: {p['msg']}")
            elif t == 'rendered': log(f">>> ExplodeOrDraw2d this=0x{p['thisp']}")
            elif t == 'sheet': log(f"=== SHEET[{p['tag']}] this=0x{p['thisp']} {p['ncol']}列 x {p['nrow']}行 ===")
            elif t == 'badsheet': log(f"  [bad sheet] this=0x{p['thisp']} ncol={p['ncol']} nrow={p['nrow']} (跳过)")
            elif t == 'colwidths': log(f"  列宽({len(p['widths'])}): " + " | ".join(f"{w:.2f}" for w in p['widths']) + "\n  累计: " + " | ".join(f"{c:.2f}" for c in p['cum']))
            elif t == 'rowheights': log(f"  行高({len(p['heights'])}): " + " | ".join(f"{h:.2f}" for h in p['heights']))
            elif t == 'location': log(f"  表位置=({p['x']:.2f},{p['y']:.2f},{p['z']:.2f}) 旋转={p['rot']:.4f}")
            elif t == 'dumpErr': log(f"  DUMP ERR: {p['msg']}")
            elif t == 'call':
                calls += 1
                u = p['ret']
                if p['isDbl']: log(f"[call {calls}] {p['name']} this=0x{p['thisp']} args={p['args']} -> {u:.4f}")
                else: log(f"[call {calls}] {p['name']} this=0x{p['thisp']} args={p['args']} -> {u}")
            elif t == 'ready': log("--- ready, 90s 窗口: 请在天正 ZOOM E / REGENALL ---")
            elif t == 'err': log("ERR", p['msg'])
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'))
            log("STACK:", msg.get('stack'))

    script.on('message', on_message)
    script.load()
    log("loaded, 90s window...")
    for i in range(18):
        time.sleep(5)
        log(f"  ...{(i+1)*5}s, calls={calls}")
    try: s.detach()
    except Exception: pass
    log(f"=== done, calls={calls} ===")
    flush()

if __name__ == "__main__":
    main()
