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
        log("attach 失败: %s" % e)
        return
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    function disasm(rva, n, label) {
        send("=== " + label + " (0x" + rva.toString(16) + ") ===");
        var a = base.add(rva);
        try {
            for (var i=0;i<n;i++) {
                var ins = Instruction.parse(a);
                send("  " + ins.address.sub(base).toString(16).padStart(6,'0') + ": " + ins.mnemonic + " " + ins.opStr);
                a = ins.next;
            }
        } catch(e) { send("  err " + e); }
    }
    disasm(0x7d540, 25, "GetLocation@TDbText");
    disasm(0x86cb0, 25, "SetLocation@TDbText");
    disasm(0x3a71b0, 20, "TBaseGetLocation@TDbText");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
