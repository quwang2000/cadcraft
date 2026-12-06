import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll");
    var hostApp = new NativeFunction(acdb.findExportByName("?acdbHostApplicationServices@@YAPEAVAcDbHostApplicationServices@@XZ"), 'pointer', []);
    var hs = hostApp();
    send("hostServices = " + hs);
    try {
        var vt = hs.readPointer();
        send("vtable = " + vt);
        for (var i=0;i<30;i++) {
            var f = vt.add(i*8).readPointer();
            var mod = Process.findModuleByAddress(f);
            var off = mod ? f.sub(mod.base).toString(16) : "";
            var name = "";
            try { name = DebugSymbol.fromAddress(f); } catch(e) {}
            send("  vtable["+i+"] = " + f + "  (" + (mod?mod.name:"?") + "+" + off + ") " + name);
        }
    } catch(e) { send("dump vtable 失败: " + e); }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(10)
    log("=== done ===")
main()
