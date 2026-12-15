import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_readstring2_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let hooked = false;
let count = 0;

// TDReadDouble（version rcx, flag rdx, filer r8, out r9）
Interceptor.attach(base.add(0x4ad4a0), {
  onEnter(args){
    if (hooked) return;
    const vtable = args[2].readPointer();
    const readString = vtable.add(0xc0).readPointer();
    send({type:'i', msg:'readString=' + readString.toString(16)});
    hooked = true;
    Interceptor.attach(readString, {
      onEnter(a){ this.out = a[1]; },
      onLeave(ret){
        if (count++ >= 60) return;
        let s = '';
        try { s = this.out.readUtf16String(40); } catch(e) {}
        // 打印 code units
        let units = [];
        try { units = this.out.readUtf16String(40).split('').map(c => c.charCodeAt(0).toString(16)); } catch(e) {}
        send({type:'h', msg:'readString 密文=' + JSON.stringify(s.slice(0,16))
          + ' units=' + units.slice(0,8).join(' ')});
      }
    });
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
