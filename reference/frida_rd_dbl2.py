import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll");
    // 反汇编 0x7ff9bc461490 完整（读 double）
    var a = ptr("0x7ff9bc461490");
    send("=== 0x7ff9bc461490 (读double) 完整 ===");
    var ins = Instruction.parse(a);
    for (var i=0;i<45;i++) { send(ins.address.toString()+" "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
