import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out5.txt"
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
    // 收集列宽/行高到去重 map（每列/每行只打印一次）
    var colWidths = {};
    var rowHeights = {};

    // GetColumnWidth@TDbSheet@@QEBANHH@Z  (this, int col, int param) -> double
    var cw = findExp("GetColumnWidth@TDbSheet@@QEBANHH@Z");
    send("GetColumnWidth = " + (cw ? cw.sub(base) : "null"));
    if (cw) Interceptor.attach(cw, {
        onEnter: function(a){ this.col = a[1].toInt32(); this.param = a[2].toInt32(); },
        onLeave: function(ret){
            var w = this.context.xmm0;
            if (this.param === 0) {  // param=0 => ×图元比例 = mm
                if (colWidths[this.col] === undefined) { colWidths[this.col] = 1; send("[列宽mm] col=" + this.col + " = " + w.toFixed(3)); }
            } else {                 // param!=0 => 图纸单位
                send("[列宽图纸单位] col=" + this.col + " = " + w.toFixed(3));
            }
        }
    });

    // GetRowHeight@TDbSheet@@QEBANH@Z  (this, int row) -> double
    var rh = findExp("GetRowHeight@TDbSheet@@QEBANH@Z");
    send("GetRowHeight = " + (rh ? rh.sub(base) : "null"));
    if (rh) Interceptor.attach(rh, {
        onEnter: function(a){ this.row = a[1].toInt32(); },
        onLeave: function(ret){
            var h = this.context.xmm0;
            if (rowHeights[this.row] === undefined) { rowHeights[this.row] = 1; send("[行高] row=" + this.row + " = " + h.toFixed(3)); }
        }
    });

    // GetColumnNum / GetRowNum -> int
    var cn = findExp("GetColumnNum@TDbSheet@@QEBAHXZ");
    var rn = findExp("GetRowNum@TDbSheet@@QEBAHXZ");
    send("GetColumnNum = " + (cn ? cn.sub(base) : "null") + "  GetRowNum = " + (rn ? rn.sub(base) : "null"));
    if (cn) Interceptor.attach(cn, { onLeave:function(){ send("[列数] = " + this.context.eax); } });
    if (rn) Interceptor.attach(rn, { onLeave:function(){ send("[行数] = " + this.context.eax); } });

    // GetColumnsWidth -> double (总宽)
    var ctw = findExp("GetColumnsWidth@TDbSheet");
    if (ctw) Interceptor.attach(ctw, { onLeave:function(){ send("[总列宽] = " + this.context.xmm0.toFixed(3)); } });

    send("已 hook，等 300 秒。请 REGEN 或缩放/点选门窗表(80F80)/砂浆表(B0B16)。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
