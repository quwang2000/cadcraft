import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out11.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    session = frida.attach(pid)
    log("=== 已 attach pid=%d ===" % pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    function findExp(kw) {
        for (var i=0;i<exps.length;i++) if (exps[i].name.indexOf(kw)>=0) return exps[i].address;
        return null;
    }
    send("base=" + base);
    var dwo = findExp("dwgOutFields@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    var dumped = {};
    function dump(t, tag) {
        var k = t.toString();
        if (dumped[k]) return; dumped[k] = 1;
        try {
            send("["+tag+"] this=" + t);
            send("["+tag+"] byte@+0x120(+0x138)=" + t.add(0x138).readU8() + "  byte@+0x108(+0x120)=" + t.add(0x120).readU8());
            var gs = t.add(0x150);
            send("["+tag+"] TGridStyle 位标志=" + gs.add(0x00).readU8() + " +0x04=" + gs.add(0x04).readU8() + " +0x08=" + gs.add(0x08).readU8() + " +0x18=" + gs.add(0x18).readU16() + " +0x1a=" + gs.add(0x1a).readU8() + " +0x30=" + gs.add(0x30).readU8());
            send("["+tag+"] TGridStyle 行距(+0x20)=" + gs.add(0x20).readDouble().toFixed(4) + " 字高(+0x28)=" + gs.add(0x28).readDouble().toFixed(4));
            // 列列表 +0x258（begin@+0x20/end@+0x28）
            var cl = t.add(0x258);
            var cbegin = cl.add(0x20).readPointer(), cend = cl.add(0x28).readPointer();
            var cn = cend.sub(cbegin).toInt32() / 8;
            var ws = [];
            for (var i=0;i<cn && i<10;i++) { var cp = cbegin.add(i*8).readPointer(); if (cp && !cp.isNull()) ws.push(cp.add(0x58).readDouble().toFixed(3)); }
            send("["+tag+"] 列数=" + cn + " 列宽=[" + ws.join(",") + "]");
            var rl = t.add(0x298);
            var rbegin = rl.add(0x20).readPointer(), rend = rl.add(0x28).readPointer();
            var rn = rend.sub(rbegin).toInt32() / 8;
            var hs = [];
            for (var i=0;i<rn && i<10;i++) { var rp = rbegin.add(i*8).readPointer(); if (rp && !rp.isNull()) hs.push(rp.add(0x20).readDouble().toFixed(3)); }
            send("["+tag+"] 行数=" + rn + " 行高=[" + hs.join(",") + "]");
        } catch(e){ send("["+tag+"] err " + e); }
    }
    if (dwo) Interceptor.attach(dwo, { onEnter:function(a){ dump(a[0], "dwgOut"); } });
    send("已 hook dwgOutFields(onEnter)，等 300 秒。请按 Ctrl+S 保存图纸。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
