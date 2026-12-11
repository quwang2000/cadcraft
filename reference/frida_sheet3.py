import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out3.txt"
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
    var eod = findExp("ExplodeOrDraw2d@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@AEAVTGGiExplodeDrawBase@@@Z");
    send("ExplodeOrDraw2d@TDbSheet = " + (eod ? eod.sub(base) : "null"));
    var dumped = {};
    if (eod) Interceptor.attach(eod, {
        onEnter: function(a){ this.t = a[0]; },
        onLeave: function(ret){
            var t = this.t;
            if (!t || t.isNull()) return;
            var k = t.toString();
            if (dumped[k]) return;
            dumped[k] = 1;
            try {
                // 表位置 +0x330 (3 double)
                var px = t.add(0x330).readDouble(), py = t.add(0x338).readDouble(), pz = t.add(0x340).readDouble();
                send("[Explode] this=" + t + " 表位置=(" + px.toFixed(1) + "," + py.toFixed(1) + "," + pz.toFixed(1) + ")");
                // 列列表 +0x258 : [data@+0, count@+8]
                var colList = t.add(0x258);
                var colCount = colList.add(8).readU32();
                var colData = colList.readPointer();
                send("[Explode] 列数=" + colCount + " colData=" + colData);
                var ws = [];
                for (var i=0; i<colCount && i<30; i++) {
                    var colPtr = colData.add(i*8).readPointer();
                    if (!colPtr || colPtr.isNull()) { ws.push("null"); continue; }
                    var w = colPtr.add(0x58).readDouble();
                    ws.push(w.toFixed(2));
                }
                send("[Explode] 列宽(+0x58) = [" + ws.join(", ") + "]");
                // 行列表 +0x298
                var rowList = t.add(0x298);
                var rowCount = rowList.add(8).readU32();
                var rowData = rowList.readPointer();
                send("[Explode] 行数=" + rowCount + " rowData=" + rowData);
                var hs = [];
                for (var i=0; i<rowCount && i<30; i++) {
                    var rowPtr = rowData.add(i*8).readPointer();
                    if (!rowPtr || rowPtr.isNull()) { hs.push("null"); continue; }
                    var h = rowPtr.add(0x20).readDouble();
                    hs.push(h.toFixed(2));
                }
                send("[Explode] 行高(+0x20) = [" + hs.join(", ") + "]");
                // 顺带 dump +0x320/+0x348 double, +0x150 TGridStyle 字高/行距
                send("[Explode] +0x320=" + t.add(0x320).readDouble().toFixed(3) + " +0x348=" + t.add(0x348).readDouble().toFixed(3));
                var gs = t.add(0x150);
                send("[Explode] TGridStyle 字高(+0x28)=" + gs.add(0x28).readDouble().toFixed(3) + " 行距(+0x20)=" + gs.add(0x20).readDouble().toFixed(3));
            } catch(e) { send("[Explode] err " + e); }
        }
    });
    send("已 hook ExplodeOrDraw2d，等 300 秒。请 REGEN 或缩放/点选表格。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
