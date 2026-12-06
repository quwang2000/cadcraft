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
    // 反汇编 TDbText::dwgInFields 从 0x3a75b8 起（tail 读取），看是否读位置点 this+0x140/0x158
    var a = base.add(0x3a75b8);
    send("=== TDbText::dwgInFields tail 读取（找 0x140/0x158 位置点）===");
    var ins = Instruction.parse(a);
    for (var i=0;i<80;i++) {
        var s = ins.mnemonic + " " + ins.opStr;
        if (s.indexOf("0x140")>=0 || s.indexOf("0x158")>=0 || s.indexOf("0x160")>=0 || s.indexOf("0x168")>=0) s = ">>> " + s;
        send(ins.address.sub(base).toString(16).padStart(6,'0') + ": " + s);
        ins = Instruction.parse(ins.next);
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
