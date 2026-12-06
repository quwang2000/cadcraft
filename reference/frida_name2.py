import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    // 枚举 RVA 0x4ad000-0x4ae000 的导出（TDReadItem 系列）
    var exps = mod.enumerateExports();
    for (var i=0;i<exps.length;i++) {
        var rva = exps[i].address.sub(base).toInt32();
        if (rva >= 0x4ad000 && rva <= 0x4ae000) {
            send("  RVA 0x" + rva.toString(16) + " = " + exps[i].name);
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
