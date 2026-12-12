import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_bytes_out.txt"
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
    dumpbytes(0x49caf7, 0x40, "random-code");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
