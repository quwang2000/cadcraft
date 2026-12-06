import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll");
    // 反汇编 0x7ff9bc461490（读 double）和 0x7ff9bc461580（读标记）
    var targets = [ptr("0x7ff9bc461490"), ptr("0x7ff9bc461580")];
    for (var t=0;t<targets.length;t++) {
        send("=== 函数 " + targets[t] + " ===");
        var ins = Instruction.parse(targets[t]);
        for (var i=0;i<25;i++) { send("  "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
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
