import frida, io, time
OUT = r"E:\my soft\CADCraft\investigation\frida_pos2_out.txt"
buf = io.StringIO()
def log(*a):
    s = " ".join(str(x) for x in a); print(s); buf.write(s+"\n")
def flush():
    with open(OUT,"w",encoding="utf-8") as f: f.write(buf.getvalue())
JS = r"""
'use strict';
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base='+base.toString(16)});

// 读 TWCString (CStringT<wchar_t>)：先试指针布局 [ptr][len]，再试 SSO 内联
function readWStr(addr) {
  try {
    let p = addr.readPointer();
    if (!p.isNull()) { return p.readUtf16String(200); }
    // SSO：前 2 字节是长度，后面是内联 UTF-16
    let len = addr.readU16();
    if (len > 0 && len < 200) { return addr.add(2).readUtf16String(len); }
  } catch(e) {}
  return null;
}

// ExplodeOrDraw2d this = TEntityBase 子对象(=完整对象+0x18)，位置点=完整对象+0x158 = this+0x140
function hookExplode(rva, label) {
  Interceptor.attach(base.add(rva), {
    onEnter(args) {
      const t = args[0];
      const x = t.add(0x140).readDouble();
      const y = t.add(0x148).readDouble();
      const z = t.add(0x150).readDouble();
      // 内容文字 = 完整对象+0x150 = this+0x138 (TWCString)
      const txt = readWStr(t.add(0x138));
      send({type:'p', label, thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), z:z.toFixed(1), txt});
    }
  });
}
let nT=0, nM=0;
Interceptor.attach(base.add(0x39c850), { onEnter(args){
  if (nT++ < 40) { const t=args[0];
    send({type:'p', label:'TDBTEXT', thisp:t.toString(16),
      x:t.add(0x140).readDouble().toFixed(1), y:t.add(0x148).readDouble().toFixed(1), z:t.add(0x150).readDouble().toFixed(1),
      txt:readWStr(t.add(0x138))});
  }
}});
Interceptor.attach(base.add(0x39b530), { onEnter(args){
  if (nM++ < 40) { const t=args[0];
    send({type:'p', label:'TDBMTEXT', thisp:t.toString(16),
      x:t.add(0x140).readDouble().toFixed(1), y:t.add(0x148).readDouble().toFixed(1), z:t.add(0x150).readDouble().toFixed(1),
      txt:readWStr(t.add(0x138))});
  }
}});
send({type:'r'});
"""
def main():
    pid = 4696
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, str(e)); flush(); return
    sc = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO", p['msg'])
            elif t=='p': log(f"[{p['label']}] this=0x{p['thisp']} pos=({p['x']},{p['y']},{p['z']}) txt={p['txt']!r}")
            elif t=='r': log("--- ready, 90s: 请在天正 ZOOM E / REGEN 触发渲染 ---")
        elif msg.get('type')=='error': log("ERR", msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("loaded, 90s window...")
    for i in range(30): time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ==="); flush()
if __name__ == "__main__":
    main()
