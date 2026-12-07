import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 28340
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll").base;
    function disasm(rva, n, label) {
        send("=== " + label + " (0x" + rva.toString(16) + ") ===");
        var a = acdb.add(rva);
        for (var i=0;i<n;i++) {
            try {
                var ins = Instruction.parse(a);
                var off = ins.address.sub(acdb).toString(16);
                send("  " + off + ": " + ins.mnemonic + " " + ins.opStr);
                a = ins.next;
            } catch(e){ send("  <?>"); a = a.add(1); }
        }
    }
    disasm(0x71490, 40, "readPoint3d 内部读 double (0x71490)");
    disasm(0x71580, 25, "readPoint3d 内部读标记 (0x71580)");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
