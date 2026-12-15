import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_flag_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

function readWStr(addr) {
  try { let p = addr.readPointer(); if (!p.isNull()) return p.readUtf16String(200);
    let len = addr.readU16(); if (len>0 && len<200) return addr.add(2).readUtf16String(len); } catch(e){}
  return null;
}

let n = 0;
Interceptor.attach(base.add(0x3a7430), {  // TDbMText::dwgInFields
  onEnter(args){ this._t = args[0]; },
  onLeave(retval){
    const t = this._t;
    const txt = readWStr(t.add(0x150));
    if (!txt || txt.length < 2) return;
    if (n++ >= 20) return;
    const flag = t.add(0x120).readU8();      // 类型 flag（解密密钥）
    const flag108 = t.add(0x108).readU8();   // +0x108 标志
    const h = t.add(0x170).readDouble();     // 字高
    const s20 = t.add(0x20).readDouble();    // 图元比例
    // 按 flag 计算 key2（r8<20: r8*5+0xd0）
    const key2 = flag < 20 ? flag*5 + 0xd0 : -1;
    const key1 = flag < 20 ? ((flag*10 + 0x72) >> 8) : -1;
    send({type:'h', msg:'=== ' + JSON.stringify(txt.slice(0,16)) + ' ==='});
    send({type:'h', msg:'  +0x120(flag)=' + flag + '  +0x108=' + flag108
      + '  key2=' + key2.toString(16) + '  key1=' + key1
      + '  字高=' + h.toFixed(4) + '  图元比例=' + s20.toFixed(1)});
  }
});
send({type:'r'});
"""

def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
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
