import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_disasm4_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    function disasm(rva, n, tag) {
        var p = base.add(rva);
        send("=== " + tag + " @ RVA 0x" + rva.toString(16) + " ===");
        for (var i=0;i<n;i++) {
            try { var ins = Instruction.parse(p); send("  +0x"+p.sub(base).toString(16)+"  "+ins.mnemonic+" "+ins.opStr); p = p.add(ins.size); }
            catch(e) { send("  err "+e); break; }
        }
    }
    disasm(0x49ff30, 60, "Layout2Wcs");
    disasm(0x4af110, 50, "TDWriteItem_CString");
    disasm(0x200c80, 50, "DoubleToTowInt");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
