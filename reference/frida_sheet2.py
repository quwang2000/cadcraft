import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out2.txt"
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
        for (var i=0;i<exps.length;i++) if (exps[i].name.indexOf(kw)>=0) return {a:exps[i].address, n:exps[i].name};
        return null;
    }
    function rva(p) { return p.sub(base); }
    send("base=" + base);
    var seen = {};
    var gc  = findExp("GetColumn@TDbSheet@@QEAAPEAVTSheetColumn@@H@Z");
    var gr  = findExp("GetRow@TDbSheet@@QEAAPEAVTSheetRow@@H@Z");
    var gcn = findExp("GetColumnNum@TDbSheet@@QEBAHXZ");
    var grn = findExp("GetRowNum@TDbSheet@@QEBAHXZ");
    var gcw = findExp("GetColumnWidth@TDbSheet@@QEBANHH@Z");
    var grh = findExp("GetRowHeight@TDbSheet@@QEBANH@Z");
    var gcp = findExp("GetCellPoint@TDbSheet@@QEBA?AVTADSGePoint3d@@HH@Z");
    send("GetColumn="+(gc?rva(gc.a):"null")+" GetRow="+(gr?rva(gr.a):"null")+" CNum="+(gcn?rva(gcn.a):"null")+" RNum="+(grn?rva(grn.a):"null")+" CWidth="+(gcw?rva(gcw.a):"null")+" RHeight="+(grh?rva(grh.a):"null")+" CellPoint="+(gcp?rva(gcp.a):"null"));
    if (gc) Interceptor.attach(gc.a, {
        onEnter:function(a){ this.t=a[0]; this.idx=a[1].toInt32(); },
        onLeave:function(ret){
            try { var k="c"+this.t+"#"+this.idx; if(seen[k])return; seen[k]=1;
                send("[GetColumn] this="+this.t+" idx="+this.idx+" W="+ret.add(0x58).readDouble().toFixed(4));
            } catch(e){ send("[GetColumn] err "+e); }
        }
    });
    if (gr) Interceptor.attach(gr.a, {
        onEnter:function(a){ this.t=a[0]; this.idx=a[1].toInt32(); },
        onLeave:function(ret){
            try { var k="r"+this.t+"#"+this.idx; if(seen[k])return; seen[k]=1;
                send("[GetRow] this="+this.t+" idx="+this.idx+" H="+ret.add(0x20).readDouble().toFixed(4));
            } catch(e){ send("[GetRow] err "+e); }
        }
    });
    function dumpPos(t, label) {
        try { send("["+label+"] this="+t+" 表位置=("+t.add(0x330).readDouble().toFixed(1)+","+t.add(0x338).readDouble().toFixed(1)+","+t.add(0x340).readDouble().toFixed(1)+")"); } catch(e){}
    }
    if (gcn) Interceptor.attach(gcn.a, { onLeave:function(ret){ var k="cn"+this.t; if(seen[k])return; seen[k]=1; send("[ColumnNum] this="+this.t+" N="+ret.toInt32()); dumpPos(this.t,"pos"); } });
    if (grn) Interceptor.attach(grn.a, { onLeave:function(ret){ var k="rn"+this.t; if(seen[k])return; seen[k]=1; send("[RowNum] this="+this.t+" N="+ret.toInt32()); dumpPos(this.t,"pos"); } });
    if (gcw) Interceptor.attach(gcw.a, { onEnter:function(a){this.t=a[0];this.p=a[1].toInt32();this.q=a[2].toInt32();}, onLeave:function(ret){ send("[CWidth] this="+this.t+" ("+this.p+","+this.q+") ret="+ret.toDouble().toFixed(2)); } });
    if (grh) Interceptor.attach(grh.a, { onEnter:function(a){this.t=a[0];this.p=a[1].toInt32();}, onLeave:function(ret){ send("[RHeight] this="+this.t+" ("+this.p+") ret="+ret.toDouble().toFixed(2)); } });
    if (gcp) Interceptor.attach(gcp.a, { onEnter:function(a){this.t=a[0];this.p=a[1].toInt32();this.q=a[2].toInt32();}, onLeave:function(ret){ try { send("[CellPoint] this="+this.t+" (r="+this.p+",c="+this.q+") =("+ret.add(0).readDouble().toFixed(1)+","+ret.add(8).readDouble().toFixed(1)+","+ret.add(16).readDouble().toFixed(1)+")"); } catch(e){} } });
    send("已 hook，等 300 秒。请 REGEN 或点选表格。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
