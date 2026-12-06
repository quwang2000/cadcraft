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
                    try { var t = ins.operands[0].value; if (t && t.sub) extra = "  -> RVA 0x" + t.sub(base).toString(16); } catch(e2) {}
                }
                if (ins.mnemonic.indexOf("jmp")===0 || ins.mnemonic.indexOf("call")===0) {
                    try { var t2 = ins.operands[0].value; if (t2 && t2.sub) extra = "  -> RVA 0x" + t2.sub(base).toString(16); } catch(e3) {}
                }
                send("  " + off + ": " + ins.mnemonic + " " + ins.opStr + extra);
                a = ins.next;
            } catch(e) { send("  @<?>"); a = a.add(1); }
        }
    }
    disasm(0x137dec0, 30, "TDReadItem(Point3d) @0x137dec0");
    disasm(0x137d4a0, 20, "TDReadDouble @0x137d4a0（对比：加密 double 读法）");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
