import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_vtblc0_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

let n = 0;
// TDReadDouble（version rcx, flag rdx, filer r8, out r9）
Interceptor.attach(base.add(0x4ad4a0), {
  onEnter(args){
    this.filer = args[2];
    this.out = args[3];
    this.version = args[0].toInt32();
  },
  onLeave(retval){
    if (n++ >= 1) return;
    const vtable = this.filer.readPointer();
    const fnc0 = vtable.add(0xc0).readPointer();
    const fn188 = vtable.add(0x188).readPointer();
    const fn158 = vtable.add(0x158).readPointer();
    send({type:'h', msg:'vtable=' + vtable.toString(16)
      + '  [0xc0]readString=' + fnc0.toString(16)
      + '  [0x188]readDouble=' + fn188.toString(16)
      + '  [0x158]readByte=' + fn158.toString(16)
      + '  version=' + this.version});
    let p = fnc0;
    for (let i = 0; i < 40; i++) {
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
