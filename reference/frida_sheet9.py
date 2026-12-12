import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out9.txt"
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
    var dwi = findExp("dwgInFields@TDbSheet@@UEAA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    send("dwgInFields = " + (dwi ? dwi.sub(base) : "null"));
    var dumped = {};
    function dumpList(t, off, tag) {
        var lst = t.add(off);
        var begin = lst.add(0x20).readPointer();
        var end = lst.add(0x28).readPointer();
        var n = end.sub(begin).toInt32() / 8;
        send("["+tag+"] 列表@+"+off.toString(16)+" begin="+begin+" end="+end+" 数量="+n);
        return {begin:begin, n:n};
    }
    function dumpSheet(t, tag) {
        var k = t.toString();
        if (dumped[k]) return; dumped[k] = 1;
        try {
            send("["+tag+"] this=" + t);
            send("["+tag+"] 表位置(+0x330)=(" + t.add(0x330).readDouble().toFixed(1)+","+t.add(0x338).readDouble().toFixed(1)+","+t.add(0x340).readDouble().toFixed(1)+")");
            var gs = t.add(0x150);
            send("["+tag+"] TGridStyle 字高(+0x28)=" + gs.add(0x28).readDouble().toFixed(3) + " 行距(+0x20)=" + gs.add(0x20).readDouble().toFixed(3));
            // 列列表 +0x258
            var col = dumpList(t, 0x258, tag+"列");
            var ws = [];
            for (var i=0;i<col.n && i<30;i++) {
                var cp = col.begin.add(i*8).readPointer();
                if (!cp || cp.isNull()) { ws.push("null"); continue; }
                ws.push(cp.add(0x58).readDouble().toFixed(3));
            }
            send("["+tag+"] 列宽(+0x58)=[" + ws.join(",") + "]");
            // 行列表 +0x298
            var row = dumpList(t, 0x298, tag+"行");
            var hs = [];
            for (var i=0;i<row.n && i<30;i++) {
                var rp = row.begin.add(i*8).readPointer();
                if (!rp || rp.isNull()) { hs.push("null"); continue; }
                hs.push(rp.add(0x20).readDouble().toFixed(3));
            }
            send("["+tag+"] 行高(+0x20)=[" + hs.join(",") + "]");
        } catch(e){ send("["+tag+"] err " + e); }
    }
    if (dwi) Interceptor.attach(dwi, { onEnter:function(a){ this.self = a[0]; }, onLeave:function(){ dumpSheet(this.self, "dwgIn"); } });
    send("已 hook dwgInFields(onLeave)，等 300 秒。请重新打开图纸。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
