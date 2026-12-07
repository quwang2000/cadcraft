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
    var exps = Process.getModuleByName("acdb24.dll").enumerateExports();
    // 找 readDouble 导出
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        if (n.indexOf("readDouble")>=0 && n.indexOf("MemoryDwgFiler")>=0) {
            send("=== " + n + " @ " + exps[i].address + " ===");
            var a = exps[i].address;
            for (var k=0;k<40;k++) {
                try {
                    var ins = Instruction.parse(a);
                    send("  " + ins.address.sub(acdb).toString(16) + ": " + ins.mnemonic + " " + ins.opStr);
                    a = ins.next;
                } catch(e){ send("  <?>"); a = a.add(1); }
            }
        }
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
