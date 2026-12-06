import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    // 反汇编 0x7ff9bc461478（负数分支）和 0x7ff9bc5c57ce（0x40 分支）
    var targets = [ptr("0x7ff9bc461478"), ptr("0x7ff9bc5c57ce")];
    for (var t=0;t<targets.length;t++) {
        send("=== " + targets[t] + " ===");
        var ins = Instruction.parse(targets[t]);
        for (var i=0;i<35;i++) { send("  "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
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
