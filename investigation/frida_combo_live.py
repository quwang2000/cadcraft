import frida, time, sys, io
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_combo_out.txt"

def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f:
        f.write(s + "\n")

JS = r"""
'use strict';
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base='+base.toString(16)});
function dumpSP(t) {
  const begin = t.add(0x38).readPointer();
  const end = t.add(0x40).readPointer();
  let hs = [];
  try { if (!begin.isNull() && !end.isNull() && end.compare(begin)>0) {
    const cnt = end.sub(begin).toInt32()/8;
    for (let i=0;i<cnt&&i<12;i++) hs.push(begin.add(i*8).readU64().toString(16));
  }} catch(e){}
  return hs;
}
let nDim=0, nM=0;
Interceptor.attach(base.add(0x278460), { onEnter(args){
  if (nDim++ >= 4) return;
  const t = args[0];
  const x = t.add(0x138).readDouble();
  const y = t.add(0x140).readDouble();
  const begin = t.add(0x20).readPointer();
  const end = t.add(0x28).readPointer();
  let hs = [];
  try { if (!begin.isNull() && !end.isNull() && end.compare(begin)>0) {
    const cnt = end.sub(begin).toInt32()/8;
    for (let i=0;i<cnt&&i<12;i++) hs.push(begin.add(i*8).readU64().toString(16));
  }} catch(e){}
  send({type:'d', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), spcnt:hs.length, sp:hs.join(' ')});
}});
Interceptor.attach(base.add(0x39b530), { onEnter(args){
  if (nM++ >= 8) return;
  const t = args[0];
  const x = t.add(0x138).readDouble();
  const y = t.add(0x140).readDouble();
  const h = t.add(0x158).readDouble();
  const rot = t.add(0x160).readDouble();
  const pw = t.add(0x188).readDouble();
  const align = t.add(0x170).readU32();
  send({type:'m', thisp:t.toString(16), x:x.toFixed(1), y:y.toFixed(1), h:h.toFixed(3), rot:rot.toFixed(4), pw:pw.toFixed(3), align:align});
}});
send({type:'r'});
"""

def main():
    pid = 22504
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO " + p['msg'])
            elif t=='d': log("[DIM2] this=0x%s pos=(%s,%s) sp[%d]=%s" % (p['thisp'], p['x'], p['y'], p['spcnt'], p['sp']))
            elif t=='m': log("[MTEXT] this=0x%s pos=(%s,%s) h=%s rot=%s pw=%s align=%s" % (p['thisp'], p['x'], p['y'], p['h'], p['rot'], p['pw'], p['align']))
            elif t=='r': log("--- READY, ZOOM E / REGEN now ---")
        elif msg.get('type')=='error': log("ERR " + msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("loaded, 120s window, live-writing...")
    for i in range(24):
        time.sleep(5)
    s.detach()
    log("=== done ===")

main()
