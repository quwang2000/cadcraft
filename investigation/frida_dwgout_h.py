import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_dwgout_h_out.txt"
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
    if (!p.isNull()) { return p.readUtf16String(300); }
    let len = addr.readU16();
    if (len > 0 && len < 300) { return addr.add(2).readUtf16String(len); }
  } catch(e) {}
  return null;
}

let n = 0;
// dwgOutFields this = 完整对象
Interceptor.attach(base.add(0x3a77b0), {
  onEnter(args){
    const t = args[0];
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 5) return;
    if (n++ >= 8) return;
    const h = t.add(0x170).readDouble();
    const pw = t.add(0x1a0).readDouble();
    const ls = t.add(0x1a8).readDouble();
    send({type:'p', thisp:t.toString(16), h:h.toFixed(6), pw:pw.toFixed(4), ls:ls.toFixed(4), txt:JSON.stringify(txt.slice(0,25))});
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
            elif t=='p': log("dwgOut前 字高=%s 页宽=%s 行距=%s 内容=%s" % (p['h'], p['pw'], p['ls'], p['txt']))
            elif t=='r': log("--- READY, 请【保存图纸 SAVE】触发 dwgOutFields ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需保存图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
