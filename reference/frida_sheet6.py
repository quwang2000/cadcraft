import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out6.txt"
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
    var dwi = findExp("dwgInFields@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    send("dwgOutFields = " + (dwo ? dwo.sub(base) : "null") + "  dwgInFields = " + (dwi ? dwi.sub(base) : "null"));
    var dumped = {};
    function hex(p, n) {
        var s = "";
        for (var i=0;i<n;i++) { s += ("0" + p.add(i).readU8().toString(16)).slice(-2) + " "; }
        return s;
    }
    function dumpSheet(t, tag) {
        var k = t.toString();
        if (dumped[k]) return; dumped[k] = 1;
        try {
            send("["+tag+"] this=" + t);
            send("["+tag+"] 表位置(+0x330)=(" + t.add(0x330).readDouble().toFixed(1)+","+t.add(0x338).readDouble().toFixed(1)+","+t.add(0x340).readDouble().toFixed(1)+")");
            // 列列表 +0x258 原始内存（前 24 字节）
            var cl = t.add(0x258);
            send("["+tag+"] 列列表+0x258 内存: " + hex(cl, 24));
            var ccount = cl.add(8).readU32();
            var cdata = cl.readPointer();
            send("["+tag+"] 列数(count@+8)=" + ccount + " data@+0=" + cdata);
            var ws = [];
            for (var i=0;i<ccount && i<20;i++) {
                var cp = cdata.add(i*8).readPointer();
                if (!cp || cp.isNull()) { ws.push("null"); continue; }
                ws.push(cp.add(0x58).readDouble().toFixed(3));
            }
            send("["+tag+"] 列宽(+0x58)=[" + ws.join(",") + "]");
            // 行列表 +0x298
            var rl = t.add(0x298);
            send("["+tag+"] 行列表+0x298 内存: " + hex(rl, 24));
            var rcount = rl.add(8).readU32();
            var rdata = rl.readPointer();
            send("["+tag+"] 行数(count@+8)=" + rcount + " data@+0=" + rdata);
            var hs = [];
            for (var i=0;i<rcount && i<20;i++) {
                var rp = rdata.add(i*8).readPointer();
                if (!rp || rp.isNull()) { hs.push("null"); continue; }
                hs.push(rp.add(0x20).readDouble().toFixed(3));
            }
            send("["+tag+"] 行高(+0x20)=[" + hs.join(",") + "]");
            // 顺带 TGridStyle 字高/行距
            var gs = t.add(0x150);
            send("["+tag+"] TGridStyle 字高(+0x28)=" + gs.add(0x28).readDouble().toFixed(3) + " 行距(+0x20)=" + gs.add(0x20).readDouble().toFixed(3));
        } catch(e){ send("["+tag+"] err " + e); }
    }
    if (dwo) Interceptor.attach(dwo, { onEnter:function(a){ dumpSheet(a[0], "dwgOut"); } });
    if (dwi) Interceptor.attach(dwi, { onEnter:function(a){ dumpSheet(a[0], "dwgIn"); } });
    send("已 hook dwgOutFields/dwgInFields，等 300 秒。请按 Ctrl+S 保存图纸（触发序列化）。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
