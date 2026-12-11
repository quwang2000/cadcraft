import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out4.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 19812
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
    // 保存/反序列化入口，必然被调用
    var dwo = findExp("dwgOutFields@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    var dwi = findExp("dwgInFields@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    send("dwgOutFields@TDbSheet = " + (dwo?dwo.sub(base):"null") + "  dwgInFields = " + (dwi?dwi.sub(base):"null"));
    var dumped = {};
    function dumpSheet(t, tag) {
        var k = t.toString();
        if (dumped[k]) return; dumped[k] = 1;
        try {
            send("["+tag+"] this=" + t + " 表位置=(" + t.add(0x330).readDouble().toFixed(1)+","+t.add(0x338).readDouble().toFixed(1)+","+t.add(0x340).readDouble().toFixed(1)+")");
            // 列列表 +0x258
            var cl = t.add(0x258);
            var ccount = cl.add(8).readU32();
            var cdata = cl.readPointer();
            send("["+tag+"] 列列表 count=" + ccount + " data=" + cdata);
            var ws = [];
            for (var i=0;i<ccount && i<30;i++) {
                var cp = cdata.add(i*8).readPointer();
                if (!cp || cp.isNull()) { ws.push("null"); continue; }
                ws.push(cp.add(0x58).readDouble().toFixed(3));
            }
            send("["+tag+"] 列宽(+0x58)=[" + ws.join(",") + "]");
            // 行列表 +0x298
            var rl = t.add(0x298);
            var rcount = rl.add(8).readU32();
            var rdata = rl.readPointer();
            var hs = [];
            for (var i=0;i<rcount && i<30;i++) {
                var rp = rdata.add(i*8).readPointer();
                if (!rp || rp.isNull()) { hs.push("null"); continue; }
                hs.push(rp.add(0x20).readDouble().toFixed(3));
            }
            send("["+tag+"] 行高(+0x20)=[" + hs.join(",") + "]");
            // TGridStyle 字高/行距
            var gs = t.add(0x150);
            send("["+tag+"] TGridStyle 字高(+0x28)=" + gs.add(0x28).readDouble().toFixed(3) + " 行距(+0x20)=" + gs.add(0x20).readDouble().toFixed(3));
        } catch(e){ send("["+tag+"] err " + e); }
    }
    if (dwo) Interceptor.attach(dwo, { onEnter:function(a){ dumpSheet(a[0], "dwgOut"); } });
    if (dwi) Interceptor.attach(dwi, { onEnter:function(a){ dumpSheet(a[0], "dwgIn"); } });
    send("已 hook dwgOutFields/dwgInFields，等 300 秒。请按 Ctrl+S 保存图纸（或重新打开）。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
