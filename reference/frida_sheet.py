import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 37700
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    function findExp(kw) {
        for (var i=0;i<exps.length;i++) if (exps[i].name.indexOf(kw)>=0) return {a:exps[i].address, n:exps[i].name};
        return null;
    }
    function rva(p) { return p.sub(base); }
    send("base=" + base);
    var sheetExps = [];
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        if (n.indexOf("Sheet")>=0 || n.indexOf("Column")>=0 || n.indexOf("GridCell")>=0 || n.indexOf("GridStyle")>=0 || n.indexOf("GridRange")>=0 || n.indexOf("Divider")>=0 || n.indexOf("Row")>=0) {
            sheetExps.push(n + " @ " + rva(exps[i].address));
        }
    }
    send("=== Sheet 相关导出 (" + sheetExps.length + ") ===");
    for (var i=0;i<sheetExps.length;i++) send(sheetExps[i]);

    function hookIt(kw, label, fieldOff) {
        var f = findExp(kw);
        if (!f) { send("未找到 " + kw); return; }
        send("hook " + kw + " -> " + f.n + " @ " + rva(f.a));
        var cnt = 0;
        Interceptor.attach(f.a, {
            onEnter: function(a){ this.t = a[0]; this.l = label; this.fo = fieldOff; },
            onLeave: function(ret){
                if (++cnt > 80) return;
                try {
                    var t = this.t;
                    var line = "[" + this.l + " #" + cnt + "] this=" + t;
                    if (this.fo >= 0) { var v = t.add(this.fo).readDouble(); line += "  [+0x" + this.fo.toString(16) + "]=" + v.toFixed(6); }
                    if (ret && ret.toInt32) line += "  ret(int)=" + ret.toInt32();
                    try { line += "  [+0x18]=" + t.add(0x18).readDouble().toFixed(3); } catch(e){}
                    try { line += "  [+0x20]=" + t.add(0x20).readDouble().toFixed(3); } catch(e){}
                    send(line);
                } catch(e){ send("[" + this.l + "] err " + e); }
            }
        });
    }
    hookIt("GetColumnWidth", "GetColumnWidth", 0x58);
    hookIt("CalculateRowHeight", "CalcRowHeight", -1);
    hookIt("SetWidth", "SetWidth", 0x58);
    hookIt("GetCellPoint", "GetCellPoint", -1);
    send("已 hook，等 150 秒。请在天正里 REGEN 或缩放/点选表格触发。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(150)
    log("=== done ===")
main()
