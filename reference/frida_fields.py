import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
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
    var draw = findExp("ExplodeOrDraw2d@TDbText@@UEBA");
    var n = 0;
    Interceptor.attach(draw, {
        onEnter: function(a){
            if (++n > 2) return;
            var t = a[0];
            var s = "["+n+"] this="+t+"\n";
            for (var o=0x0; o<=0x1a0; o+=8) {
                try {
                    var v = t.add(o).readDouble();
                    if (v != 0 && Math.abs(v) < 1e10) s += "  +0x"+o.toString(16)+"="+v.toFixed(4);
                } catch(e){}
            }
            send(s);
        }
    });
    send("已 hook，等 150 秒。请 REGEN 触发渲染");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(150)
    log("=== done ===")
main()
