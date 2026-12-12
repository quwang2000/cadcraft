import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_str2_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    var tbl = base.add(0x9a1f60);
    for (var i=0;i<8;i++) {
        var objp = tbl.add(i*8).readPointer();
        if (!objp || objp.isNull()) { send("["+i+"] null"); continue; }
        var datap = objp.readPointer();
        var slen = objp.add(8).readU32();
        send("["+i+"] obj=" + objp + " datap=" + datap + " len=" + slen);
        if (datap && !datap.isNull()) {
            var s = "";
            for (var j=0;j<16 && j<slen;j++) {
                var u = datap.add(j*2).readU16();
                if (u==0) break;
                s += ("0"+u.toString(16)).slice(-4) + " ";
            }
            send("["+i+"] units: " + s);
        }
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
main()
