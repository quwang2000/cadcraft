import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out10.txt"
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
    var dumped = {};
    if (dwi) Interceptor.attach(dwi, { onEnter:function(a){ this.self = a[0]; }, onLeave:function(){ dump(this.self); } });
    function dump(t) {
        var k = t.toString();
        if (dumped[k]) return; dumped[k] = 1;
        try {
            send("this=" + t);
            // byte@+0x120 = TEntityBase 的 +0x120 = TDbSheet + 0x18 + 0x120 = +0x138
            send("byte@+0x120(TDbSheet+0x138) = " + t.add(0x138).readU8());
            send("byte@+0x108(TDbSheet+0x120) = " + t.add(0x120).readU8());
            // TGridStyle +0x150
            var gs = t.add(0x150);
            send("TGridStyle 位标志(+0x00) = " + gs.add(0x00).readU8());
            send("TGridStyle +0x04 = " + gs.add(0x04).readU8() + "  +0x08 = " + gs.add(0x08).readU8());
            send("TGridStyle +0x18(ushort) = " + gs.add(0x18).readU16() + "  +0x1a = " + gs.add(0x1a).readU8());
            send("TGridStyle +0x30 = " + gs.add(0x30).readU8());
            // TDividerStyle ×3
            for (var i=0;i<3;i++) {
                var d = t.add(0x188 + i*0x18);
                send("TDividerStyle["+i+"] type(+0x00) = " + d.add(0x00).readU8() + "  +0x04(ushort)=" + d.add(0x04).readU16() + "  +0x10(double)=" + d.add(0x10).readDouble().toFixed(2));
            }
            // 顺带 +0x320/+0x328/+0x348/+0x350
            send("+0x320(double)=" + t.add(0x320).readDouble().toFixed(3) + " +0x328(byte)=" + t.add(0x328).readU8());
            send("+0x348(double)=" + t.add(0x348).readDouble().toFixed(3) + " +0x350(byte)=" + t.add(0x350).readU8());
        } catch(e){ send("err " + e); }
    }
    send("已 hook dwgInFields，等 300 秒。请重新打开图纸。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
