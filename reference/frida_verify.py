import frida

OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base = " + base + "  size = " + mod.size);
    function dump(rva, name) {
        var a = base.add(rva);
        try {
            var bytes = a.readByteArray(16);
            var hex = "";
            var u = new Uint8Array(bytes);
            for (var i=0;i<16;i++) hex += ("0"+u[i].toString(16)).slice(-2) + " ";
            send(name + " @ " + a + " : " + hex);
        } catch(e) { send(name + " @ " + a + " : 读失败 " + e); }
    }
    dump(0x7d540, "GetCenter");
    dump(0x86cb0, "SetCenter");
    dump(0x3a71f0, "TBaseSetLocation");
    dump(0x3a7520, "dwgInFields@TDbText");
    dump(0x39a280, "ctor(?)");
    // 枚举导出找 TDbText 构造函数
    send("=== 枚举 TDbText 相关导出 ===");
    var exps = mod.enumerateExports();
    for (var i=0;i<exps.length;i++) {
        if (exps[i].name.indexOf("TDbText") >= 0 && (exps[i].name.indexOf("cctor")>=0 || exps[i].name.indexOf("ctor")>=0 || exps[i].name.indexOf("dwgIn")>=0 || exps[i].name.indexOf("Location")>=0)) {
            send("  " + exps[i].address.sub(base).toString(16) + "  " + exps[i].name);
        }
    }
    ''')
    def on_msg(msg, data):
        if msg['type'] == 'send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    import time; time.sleep(8)
    log("=== done ===")

main()
