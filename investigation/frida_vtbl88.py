import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_vtbl88_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let n = 0;
// TDReadHardPointerId thunk（跳 vtable 0x88）
Interceptor.attach(base.add(0x4ad5d0), {
  onEnter(args){
    this.filer = args[2];  // r8 = filer
    this.out = args[3];    // r9 = out
  },
  onLeave(retval){
    if (n++ >= 1) return;
    const vtable = this.filer.readPointer();
    const fn = vtable.add(0x88).readPointer();
    const fn88 = fn; // readHardPointerId
    const fn98 = vtable.add(0x98).readPointer();
    const fnc0 = vtable.add(0xc0).readPointer(); // readString
    send({type:'h', msg:'vtable=' + vtable.toString(16)
      + '  [0x88]=' + fn88.toString(16) + '  [0x98]=' + fn98.toString(16)
      + '  [0xc0]=' + fnc0.toString(16)});
    // 反汇编 [0x88] 前 20 条
    let p = fn88;
    for (let i = 0; i < 20; i++) {
      try {
        const insn = Instruction.parse(p);
        send({type:'h', msg:'  ' + insn.mnemonic + ' ' + insn.opStr});
        p = insn.next;
      } catch(e) { p = p.add(1); }
    }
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
