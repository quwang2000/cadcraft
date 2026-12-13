import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_offset_out.txt"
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
const getColWidth= new NativeFunction(base.add(0x2ae5d0), 'double', ['pointer','int']);
const getRowHeight=new NativeFunction(base.add(0x2aec20), 'double', ['pointer','int']);

let done = new Set();
function dumpObj(thisp, tag) {
    if (done.has(thisp.toString())) return;
    done.add(thisp.toString());
    const ncol = getColNum(thisp), nrow = getRowNum(thisp);
    if (ncol < 0 || ncol > 100 || nrow < 0 || nrow > 200) return;
    send({type:'sheet', tag:tag, thisp:thisp.toString(16), ncol:ncol, nrow:nrow});
    // 每列：GetColumn -> TSheetColumn*，读 +0x50/+0x58/+0x60 的 double，对比 GetColumnWidth
    for (let c = 0; c < ncol; c++) {
        const cp = getColumn(thisp, c);
        const w = getColWidth(thisp, c);
        const d50 = cp.readDouble(), d58 = cp.add(0x58).readDouble(), d60 = cp.add(0x60).readDouble();
        send({type:'col', c:c, ptr:cp.toString(16), w:w,
              d50:d50, d58:d58, d60:d60});
    }
    // 每行：GetRow -> TSheetRow*，读 +0x18/+0x20/+0x28 的 double，对比 GetRowHeight
    for (let r = 0; r < nrow && r < 6; r++) {
        const rp = getRow(thisp, r);
        const h = getRowHeight(thisp, r);
        const d18 = rp.readDouble(), d20 = rp.add(0x20).readDouble(), d28 = rp.add(0x28).readDouble();
        send({type:'row', r:r, ptr:rp.toString(16), h:h,
              d18:d18, d20:d20, d28:d28});
    }
}

Interceptor.attach(base.add(0x2ae510), {
    onEnter(args) { this._t = args[0]; },
    onLeave(r) { dumpObj(this._t, 'getcolnum'); }
});
Interceptor.attach(base.add(0x2ad910), {
    onEnter(args) { this._t = args[0]; },
    onLeave(r) { dumpObj(this._t, 'explode'); }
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
            elif t == 'sheet': log(f"=== SHEET[{p['tag']}] this=0x{p['thisp']} {p['ncol']}x{p['nrow']} ===")
            elif t == 'col': log(f"  col[{p['c']}] ptr=0x{p['ptr']} GetColumnWidth={p['w']:.4f}  +0x50={p['d50']:.4f} +0x58={p['d58']:.4f} +0x60={p['d60']:.4f}")
            elif t == 'row': log(f"  row[{p['r']}] ptr=0x{p['ptr']} GetRowHeight={p['h']:.4f}  +0x18={p['d18']:.4f} +0x20={p['d20']:.4f} +0x28={p['d28']:.4f}")
            elif t == 'ready': log("--- ready, 90s 窗口: 天正 ZOOM E ---")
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
