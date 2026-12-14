import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_field_container3_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});
function readWStr(addr){ try{let p=addr.readPointer(); if(!p.isNull())return p.readUtf16String(200); let l=addr.readU16(); if(l>0&&l<200)return addr.add(2).readUtf16String(l);}catch(e){} return null; }

let n = 0;
Interceptor.attach(base.add(0x3a7430), {
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 5) return;
    if (n++ >= 2) return;
    const h = t.add(0x170).readDouble();
    send({type:'h', msg:'=== 字高='+h.toFixed(4)+' 内容='+JSON.stringify(txt.slice(0,12))+' ==='});
    // 读 +0xb8 起 0x60 字节，找指向的地址，读那些地址的 double
    for (let off = 0xb8; off <= 0x110; off += 8) {
      const p = t.add(off).readPointer();
      if (p.isNull() || p.compare(ptr('0x10000')) < 0) continue;
      try {
        // 读 p 处连续 4 个 double
        let vals = [];
        for (let j=0;j<4;j++) { const v = p.add(j*8).readDouble(); if(Number.isFinite(v) && Math.abs(v)>0.001) vals.push(v.toFixed(4)); }
        if (vals.length) send({type:'h', msg:'  [+'+off.toString(16)+'] -> '+p.toString(16)+' doubles='+vals.join(',')});
      } catch(e){}
    }
  }
});
send({type:'r'});
"""
def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 22504
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def onm(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO "+p['msg'])
            elif t=='h': log(p['msg'])
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
