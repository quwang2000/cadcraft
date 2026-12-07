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
            if (++n > 8) return;
            var t = a[0];
            // 内容 CString：+0x148 是 TWCString，MFC CStringW 布局 = [ptr][len][cap]
            var s = "";
            try {
                var p = t.add(0x148).readPointer();
                var len = t.add(0x150).readU32();
                var cap = t.add(0x158).readU32();
                if (p && !p.isNull() && len < 1000) {
                    s = p.readUtf16String(len);
                }
            } catch(e){}
            // 字高 +0x158（但和 cap 冲突，改用 +0x160 读）
            var h = t.add(0x158).readDouble();
            send("["+n+"] 字高="+h.toFixed(2)+" 内容="+JSON.stringify(s));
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
