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
    // 反汇编 TDbText::dwgInFields (0x3a7520) 完整代码，150 字节
    var a = base.add(0x3a7520);
    var ins = Instruction.parse(a);
    for (var i=0;i<40;i++) {
        send(ins.address.sub(base).toString(16).padStart(6,'0') + ": " + ins.mnemonic + " " + ins.opStr);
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
