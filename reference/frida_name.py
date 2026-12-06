import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    // 找 RVA 0x7dec0 / 0x7d5d0 / 0x7e470 / 0x7dec0 / 0x7d4a0 的导出名
    var targets = [0x7dec0, 0x7d5d0, 0x7e470, 0x7d4a0, 0x7da60, 0x7de60];
    var exps = mod.enumerateExports();
    for (var i=0;i<exps.length;i++) {
        var rva = exps[i].address.sub(base).toInt32();
        for (var j=0;j<targets.length;j++) {
            if (rva >= targets[j]-8 && rva <= targets[j]+8) {
                send("  RVA 0x" + rva.toString(16) + " = " + exps[i].name);
            }
        }
    }
    // 反汇编 0x7dec0 看它读几个 double
    send("=== 反汇编 0x7dec0（读位置点的函数）===");
    var a = base.add(0x7dec0);
    var ins = Instruction.parse(a);
    for (var i=0;i<20;i++) { send(ins.address.sub(base).toString(16).padStart(6,'0')+": "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
