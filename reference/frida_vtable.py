import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_vtable_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    // TDbSheet vftable 0x6f6dd0（AcDbEntity 子表）
    var vt = base.add(0x6f6dd0);
    for (var i=0;i<48;i++) {
        var fp = vt.add(i*8).readPointer();
        if (fp.isNull()) continue;
        var rva = fp.sub(base);
        send("vftable[" + i + "] = 0x" + rva.toString(16));
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
