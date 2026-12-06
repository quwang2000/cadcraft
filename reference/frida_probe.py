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
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base + " size=" + mod.size.toString(16));
    var exps = mod.enumerateExports();
    var kw = ["GetCenter","GetLocation","SetLocation","TBaseGetLocation","dwgInFields","dwgOutFields","GetRotation"];
    var hit = 0;
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        for (var k=0;k<kw.length;k++) {
            if (n.indexOf(kw[k])>=0) {
                send("  " + n + " @ RVA 0x" + exps[i].address.sub(base).toString(16));
                hit++; break;
            }
        }
    }
    send("命中 " + hit + " 个导出");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
