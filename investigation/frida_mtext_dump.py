import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_mtext_dump_out.txt"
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
Interceptor.attach(base.add(0x39b530), { onEnter(args){
  const t = args[0];
  const full = t.sub(0x18);
  const h = full.add(0x170).readDouble();  // 字高
  // 只捕获字高 != 3.5 的（大段说明文字：5.0 / 2.7）
  if (Math.abs(h - 3.5) < 0.01) return;
  if (n++ >= 8) return;
  const txt = readWStr(full.add(0x150));
  send({type:'h', msg:'=== MTEXT full='+full.toString(16)+' 内容='+JSON.stringify(txt)+' ==='});
  for (let off = 0x148; off <= 0x1b8; off += 8) {
    const v = full.add(off).readDouble();
    if (Number.isFinite(v) && (v > 0.01 || v < -0.01)) {
      send({type:'f', off:'0x'+off.toString(16), v:v.toFixed(6)});
    }
  }
}});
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
            elif t=='h': log(p['msg'])
            elif t=='f': log("  [+%s] = %s" % (p['off'], p['v']))
            elif t=='r': log("--- READY, ZOOM E / REGEN now ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 90s window...")
    for i in range(18): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
