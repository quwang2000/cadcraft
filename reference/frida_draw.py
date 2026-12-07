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
    var viewport = findExp("ViewportDraw@TEntityBase@@");
    send("ExplodeOrDraw2d@TDbText=" + draw + " ViewportDraw@TEntityBase=" + viewport);
    var n = 0;
    // hook ExplodeOrDraw2d：读 this 字段（图元比例+0x8、锚点+0x158、height+0x170）
    Interceptor.attach(draw, {
        onEnter: function(a){
            if (++n > 15) return;
            var t = a[0];  // this = TDbText
            try {
                var s08 = t.add(0x8).readDouble();
                var ax = t.add(0x158).readDouble(), ay = t.add(0x160).readDouble(), az = t.add(0x168).readDouble();
                var h = t.add(0x170).readDouble();
                send("["+n+"] this="+t+" 图元比例+0x8="+s08.toFixed(6)+" 锚点=("+ax.toFixed(1)+","+ay.toFixed(1)+","+az.toFixed(1)+") height+0x170="+h.toFixed(4));
            } catch(e){ send("["+n+"] err "+e); }
        }
    });
    send("已 hook，等 180 秒。请在天正里【REGEN 或点选文字】触发渲染");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
