import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_readstring_pos_out.txt"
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

Interceptor.attach(base.add(0x4ad4a0), {  // TDReadDouble
  onEnter(args){
    if (hooked) return;
    const vtable = args[2].readPointer();
    const readString = vtable.add(0xc0).readPointer();
    hooked = true;
    Interceptor.attach(readString, {
      onEnter(a){
        this.filer = a[0];
        this.out = a[1];
        // filer+0x1b8 是 bit 位置（readString 反汇编 mov rdi,[r12+0x1b8]）
        try { this.bitpos = this.filer.add(0x1b8).readS64(); } catch(e) { this.bitpos = -1; }
      },
      onLeave(ret){
        if (count++ >= 80) return;
        let units = [];
        try {
          const p = this.out.readPointer();  // out 是 &wchar*，先解引用
          const s = p.readUtf16String(30);
          for (let i = 0; i < Math.min(s.length, 10); i++) units.push(s.charCodeAt(i).toString(16));
        } catch(e) {}
        // 也尝试 readCString（char*）
        let units2 = [];
        try {
          const p = this.out.readPointer();
          const s2 = p.readCString(30);
          for (let i = 0; i < Math.min(s2.length, 10); i++) units2.push(s2.charCodeAt(i).toString(16));
        } catch(e) {}
        send({type:'h', msg:'readString bitpos=' + this.bitpos
          + ' utf16=' + units.join(' ')
          + ' cstr=' + units2.join(' ')});
      }
    });
    send({type:'i', msg:'hooked readString'});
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
