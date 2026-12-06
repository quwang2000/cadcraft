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
    // 反汇编 TDReadPoint3d (0x4adec0)，看它读几个 double
    var a = base.add(0x4adec0);
    send("=== TDReadPoint3d 反汇编 ===");
    var ins = Instruction.parse(a);
    for (var i=0;i<30;i++) { send(ins.address.sub(base).toString(16).padStart(6,'0')+": "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
