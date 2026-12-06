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
    // hook TDReadPoint3d，读 filer(r8) 的 vtable 0x1a8 指向的 readPoint3d，反汇编它
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(args) {
            var filer = args[2];  // r8 = filer (rcx=版本? edx=类型? r8=filer, r9=out)
            // 实际签名 TDReadPoint3d(版本ecx, 类型edx, filer r8, out r9)，但 Frida args 是 rcx=args[0],rdx=args[1],r8=args[2],r9=args[3]
            var filer = args[2];
            try {
                var vt = filer.readPointer();
                var rp = vt.add(0x1a8).readPointer();
                send("readPoint3d @ " + rp + " (模块 " + Process.findModuleByAddress(rp).name + ")");
                // 反汇编 readPoint3d 前 25 条
                var ins = Instruction.parse(rp);
                for (var i=0;i<25;i++) {
                    send("  " + ins.mnemonic + " " + ins.opStr);
                    ins = Instruction.parse(ins.next);
                }
                this.done = true;
            } catch(e) { send("读 vtable 失败: " + e); }
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked TDReadPoint3d，需重新打开图纸触发 dwgInFields ===")
    time.sleep(60)
    log("=== done ===")
main()
