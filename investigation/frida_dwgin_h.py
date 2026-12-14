import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_dwgin_h_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

function readWStr(addr) {
  try {
    let p = addr.readPointer();
    if (!p.isNull()) { return p.readUtf16String(400); }
    let len = addr.readU16();
    if (len > 0 && len < 400) { return addr.add(2).readUtf16String(len); }
  } catch(e) {}
  return null;
}

let n = 0;
Interceptor.attach(base.add(0x3a7430), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;
    const txt = readWStr(t.add(0x150));
    // 只捕获内容非空（大段说明文字）
    if (!txt || txt.length < 5) return;
    if (n++ >= 8) return;
    const h = t.add(0x170).readDouble();
    const pw = t.add(0x1a0).readDouble();
    const ls = t.add(0x1a8).readDouble();
    const wf = t.add(0x148).readDouble();
    const align = t.add(0x188).readDouble();
    send({type:'p', thisp:t.toString(16), h:h.toFixed(6), wf:wf.toFixed(4), pw:pw.toFixed(4), ls:ls.toFixed(4), align:align.toFixed(2), txt:JSON.stringify(txt.slice(0,30))});
  }
});
send({type:'r'});
"""
def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 4696
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def onm(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO "+p['msg'])
            elif t=='p': log("字高=%s 高宽比=%s 页宽=%s 行距=%s 对齐=%s 内容=%s" % (p['h'], p['wf'], p['pw'], p['ls'], p['align'], p['txt']))
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
