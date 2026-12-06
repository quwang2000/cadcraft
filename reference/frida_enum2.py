import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 15500
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
    var kw = ["TDReadItem","TDWriteItem","TDReadDouble","TDReadPoint3d","TgDataEncrypt","ReadPoint3d","WritePoint3d","ReadDouble","WriteDouble"];
    var hit = 0;
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        for (var k=0;k<kw.length;k++) {
            if (n.indexOf(kw[k])>=0) {
                send("  RVA 0x" + exps[i].address.sub(base).toString(16) + " = " + n);
                hit++; break;
            }
        }
    }
    send("命中 " + hit + " 个");
    // 同时 dump 0x3a75e0 附近的 call 指令字节，手动确认 call 目标
    var a = base.add(0x3a75e0);
    var s = "0x3a75e0: ";
    for (var i=0;i<32;i++) s += ("0"+a.add(i).readU8().toString(16)).slice(-2) + " ";
    send(s);
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
