import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_text_elev_out.txt"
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

// 标高符号 getter（主动调用）
const getBaseLen   = new NativeFunction(base.add(0x35b0b0), 'double', ['pointer','int']);
const getElev1     = new NativeFunction(base.add(0x35f980), 'int',    ['pointer','pointer']);

// 文字对齐 getter
const getAlignment = new NativeFunction(base.add(0x39e800), 'int',    ['pointer']);

let elevDone = new Set();
// 被动 hook GetBaseLen：args[0] 是天正传的正确 this（与 ExplodeOrDraw2d 的 this 可能不同，多重继承调整）
Interceptor.attach(base.add(0x35b0b0), {
    onEnter(args) { this._t = args[0]; this._arg = args[1].toInt32(); },
    onLeave(retval) {
        const k = this._t.toString() + '|' + this._arg;
        if (elevDone.has(k)) return;
        elevDone.add(k);
        // 用被动收到的正确 this 主动读（避免 ExplodeOrDraw2d this 不一致）
        const bl0 = getBaseLen(this._t, 0);
        const bl1 = getBaseLen(this._t, 1);
        const e1 = Memory.alloc(8); const r1 = getElev1(this._t, e1);
        send({type:'elev', thisp:this._t.toString(16), arg:this._arg,
              baseLen0:bl0, baseLen1:bl1, elev1:e1.readDouble(), elev1ret:r1});
    }
});

// 被动 hook GetAlignment@TDbText：抓正确 this + 主动读对齐码
const alignSeen = {};
Interceptor.attach(base.add(0x39e800), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        const k = this._t.toString();
        if (alignSeen[k]) return;
        alignSeen[k] = 1;
        const a2 = getAlignment(this._t);
        send({type:'align', thisp:this._t.toString(16), active:a2});
    }
});
// 被动 hook GetShowWidth@TDbMText（多行文字宽度，double）
Interceptor.attach(base.add(0x39fe30), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        const v = new Float64Array(this.context.xmm0)[0];
        send({type:'showWidth', thisp:this._t.toString(16), w:v});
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
            elif t == 'elevRendered': log(f">>> 标高渲染 this=0x{p['thisp']}")
            elif t == 'elev':
                log(f"=== 标高[{p['tag']}] this=0x{p['thisp']} ===")
                log(f"  GetBaseLen(0)={p['baseLen0']:.4f}  GetBaseLen(1)={p['baseLen1']:.4f}")
                log(f"  GetDefaultTextLocation=({p['txtLoc'][0]:.2f},{p['txtLoc'][1]:.2f},{p['txtLoc'][2]:.2f})")
                log(f"  GetEcsOriginPt=({p['ecsOrg'][0]:.2f},{p['ecsOrg'][1]:.2f})")
                log(f"  GetElev1={p['elev1']:.4f} (ret={p['elev1ret']})")
            elif t == 'align':
                log(f">>> 文字对齐 this=0x{p['thisp']} 被动ret={p['ret']} 主动={p['active']}")
            elif t == 'showWidth':
                log(f">>> MText 宽度 this=0x{p['thisp']} w={p['w']:.4f}")
            elif t == 'ready': log("--- ready, 90s: 天正 ZOOM E / REGENALL ---")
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
