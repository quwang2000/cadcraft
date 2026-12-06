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
    function dumpbytes(rva, n, label) {
        var a = base.add(rva);
        var s = label + ": ";
        for (var i=0;i<n;i++) s += ("0"+a.add(i).readU8().toString(16)).slice(-2) + " ";
        send(s);
    }
    dumpbytes(0x137dc00, 64, "0x137dc00");
    dumpbytes(0x137dec0, 64, "0x137dec0");
    // 枚举 0x137d000-0x137e000 的导出名
    send("=== 0x137d000-0x137e000 导出 ===");
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    for (var i=0;i<exps.length;i++) {
        var rva = exps[i].address.sub(base).toInt32();
        if (rva >= 0x137d000 && rva < 0x137e000) {
            send("  RVA 0x" + rva.toString(16) + " = " + exps[i].name);
        }
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
