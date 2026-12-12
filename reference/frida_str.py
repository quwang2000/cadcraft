import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_str_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    // Layout2Wcs 里的字符串常量（RVA 从 lea rip 算）
    function readw(rva, n) {
        var p = base.add(rva);
        var s = "";
        for (var i=0;i<n;i++) { var u = p.add(i*2).readU16(); if (u==0) break; s += String.fromCharCode(u); }
        return s;
    }
    send("0x4c83e0 = " + JSON.stringify(readw(0x4c83e0, 40)));
    send("0x4c83f0 = " + JSON.stringify(readw(0x4c83f0, 40)));
    send("0x4c8400 = " + JSON.stringify(readw(0x4c8400, 40)));
    send("0x4c8410 = " + JSON.stringify(readw(0x4c8410, 40)));
    send("0x4c8420 = " + JSON.stringify(readw(0x4c8420, 40)));
    send("0x4c8430 = " + JSON.stringify(readw(0x4c8430, 40)));
    send("0x4c8440 = " + JSON.stringify(readw(0x4c8440, 40)));
    send("0x4c8450 = " + JSON.stringify(readw(0x4c8450, 40)));
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
