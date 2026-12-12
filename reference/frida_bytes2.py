import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_bytes2_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    function dumpbytes(rva, n, tag) {
        var p = base.add(rva);
        var s = "";
        for (var i=0;i<n;i++) { s += ("0"+p.add(i).readU8().toString(16)).slice(-2) + " "; }
        send(tag + " @0x" + rva.toString(16) + ": " + s);
    }
    dumpbytes(0x4c83e0, 48, "str-4c83e0");
    dumpbytes(0x9a1f60, 48, "buf-9a1f60");
    // 也读 Layout2Wcs 里其它 lea rip 的字符串：0x4c8429, 0x4c8440, 0x4c8457 附近
    dumpbytes(0x4c8420, 48, "str-4c8420");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
