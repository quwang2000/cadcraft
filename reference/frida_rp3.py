import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll");
    // 枚举 readPoint3d 导出
    var exps = acdb.enumerateExports();
    for (var i=0;i<exps.length;i++) {
        if (exps[i].name.indexOf("readPoint3d")>=0) {
            send("导出: " + exps[i].name + " @ " + exps[i].address);
            // 反汇编
            var ins = Instruction.parse(exps[i].address);
            for (var j=0;j<30;j++) { send("  " + ins.mnemonic + " " + ins.opStr); ins = Instruction.parse(ins.next); }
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
