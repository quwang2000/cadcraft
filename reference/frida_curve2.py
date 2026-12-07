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
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    var kw = ["dwgInFields@TDbCurveEntity", "dwgInFields@TDbEntity", "dwgInFields@AcDbEntity", "dwgInFields@AcDbCurve"];
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        for (var k=0;k<kw.length;k++) {
            if (n.indexOf(kw[k])>=0) {
                send("  RVA 0x" + exps[i].address.sub(tch).toString(16) + " = " + n);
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
