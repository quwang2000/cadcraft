import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 15500
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    function disasm(rva, n, label) {
        send("=== " + label + " ===");
        var a = base.add(rva);
        for (var i=0;i<n;i++) {
            try {
                var ins = Instruction.parse(a);
                var off = ins.address.sub(base).toString(16).padStart(6,'0');
                var extra = "";
                if (ins.mnemonic === "call") {
                    try {
                        var tgt = ins.operands[0].value;
                        if (tgt && tgt.sub) extra = "  -> RVA 0x" + tgt.sub(base).toString(16);
                    } catch(e2) {}
                }
                send("  " + off + ": " + ins.mnemonic + " " + ins.opStr + extra);
                a = ins.next;
            } catch(e) {
                // 遇到无法解析的指令，按字节继续
                send("  @" + a.sub(base).toString(16).padStart(6,'0') + ": <?>");
                a = a.add(1);
            }
        }
    }
    disasm(0x3a7520, 80, "TDbText::dwgInFields 后续（找 TDReadItem Point3d 调用）");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
