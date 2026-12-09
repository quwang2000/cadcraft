import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_textheight_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 28340
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    function findExp(kw) {
        for (var i=0;i<exps.length;i++) if (exps[i].name.indexOf(kw)>=0) return exps[i].address;
        return null;
    }
    var getTextParts = findExp("GetTextParts@TDbText@@QEBAHAEAV");
    send("GetTextParts = " + getTextParts + "  base=" + tch);
    var n = 0;
    Interceptor.attach(getTextParts, {
        onEnter: function(a){
            this.list = a[1];
        },
        onLeave: function(ret){
            if (++n > 40) return;
            try {
                var count = this.list.add(8).readU32();
                var dataPtr = this.list.readPointer();
                var line = "[" + n + "] count=" + count + " ";
                for (var i=0;i<count && i<12;i++) {
                    var part = dataPtr.add(i * 0x58);
                    var h1 = part.add(0x40).readDouble();
                    var h2 = part.add(0x48).readDouble();
                    var sp = part.add(0x20).readPointer();
                    var slen = part.add(0x28).readU32();
                    var s = "";
                    if (sp && !sp.isNull() && slen < 200) {
                        try { s = sp.readUtf16String(slen); } catch(e){}
                    }
                    line += "{" + s + ":h1=" + h1.toFixed(2) + ",h2=" + h2.toFixed(2) + "} ";
                }
                send(line);
            } catch(e){ send("[" + n + "] err " + e); }
        }
    });
    send("已 hook，等 180 秒。请在天正里点选含中英文的文字触发 GetTextParts");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
