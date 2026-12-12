import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_sheet_out8.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    session = frida.attach(pid)
    log("=== 已 attach pid=%d ===" % pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    send("base=" + base);
    // 反汇编 GetAt (RVA 0xb070) 和 GetLimbSize (RVA 0x9730)
    function disasm(rva, n, tag) {
        var p = base.add(rva);
        send("=== " + tag + " @ 0x" + rva.toString(16) + " ===");
        for (var i=0;i<n;i++) {
            try {
                var ins = Instruction.parse(p);
                send("  " + p.sub(base) + "  " + ins.mnemonic + " " + ins.opStr);
                p = p.add(ins.size);
            } catch(e) { send("  err " + e); break; }
        }
    }
    disasm(0xb070, 24, "GetAt TDPtrList::operator[]");
    disasm(0x9730, 16, "GetLimbSize");

    // hook GetAt，读返回值 +0x58 / +0x20
    var getat = base.add(0xb070);
    var cnt = 0;
    Interceptor.attach(getat, {
        onEnter: function(a){ this.self = a[0]; this.idx = a[1].toInt32(); },
        onLeave: function(ret){
            cnt++;
            if (cnt > 200) return;
            var p = ret;
            if (!p || p.isNull()) return;
            try {
                var w = p.add(0x58).readDouble();
                var h = p.add(0x20).readDouble();
                // 只打印「合理」的列宽(5~500)或行高(3~100)
                if ((w>5 && w<500) || (h>3 && h<100)) {
                    send("[GetAt#" + cnt + "] idx=" + this.idx + " elem=" + p + "  +0x58=" + w.toFixed(3) + "  +0x20=" + h.toFixed(3));
                }
            } catch(e){}
        }
    });
    send("已 hook GetAt，等 300 秒。请重新打开图纸触发序列化遍历列/行。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(300)
    log("=== done ===")
main()
