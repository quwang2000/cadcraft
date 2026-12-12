import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out13.txt"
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
    var inSheet = false;
    var dwo = findExp("dwgOutFields@TDbSheet@@UEBA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    if (dwo) {
        Interceptor.attach(dwo, {
            onEnter:function(a){ inSheet = true; send("[dwgOut] this=" + a[0]); },
            onLeave:function(){ inSheet = false; send("[dwgOut] done"); }
        });
    }
    // TDWriteItem 重载：byte 0x4aec20, ushort 0x4aedc0, double 0x4af030, CString 0x4af110, int 0x4ae5d0
    function hookItem(rva, name, kind) {
        Interceptor.attach(base.add(rva), {
            onEnter:function(a){
                if (!inSheet) return;
                var typ = a[1].toInt32();
                var val;
                if (kind=="byte") val = a[3].toInt32();
                else if (kind=="ushort") val = a[3].toInt32();
                else if (kind=="double") val = this.context.xmm3;
                else if (kind=="int") val = a[3].toInt32();
                else val = "?";
                send("[TDWriteItem:"+name+"] 类型=" + typ + " 值=" + val);
            }
        });
    }
    hookItem(0x4aec20, "byte", "byte");
    hookItem(0x4aedc0, "ushort", "ushort");
    hookItem(0x4af030, "double", "double");
    hookItem(0x4af110, "CString", "cstr");
    hookItem(0x4ae5d0, "int", "int");
    hookItem(0x4aea00, "Point3d", "pt");
    hookItem(0x4ae8f0, "hardpointer", "hp");
    hookItem(0x4ae970, "softpointer", "sp");
    send("已 hook dwgOutFields + TDWriteItem，等 300 秒。请 SAVEAS 另存为（触发完整序列化）。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
