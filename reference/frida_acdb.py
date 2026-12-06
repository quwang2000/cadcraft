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
    // 枚举 acdb24.dll 找 readPoint3d
    var acdb = Process.getModuleByName("acdb24.dll");
    var exps = acdb.enumerateExports();
    var hits = [];
    for (var i=0;i<exps.length;i++) {
        var n = exps[i].name;
        if (n.indexOf("readPoint3d")>=0 || n.indexOf("ReadPoint3d")>=0 || n.indexOf("readPoint")>=0) {
            hits.push(exps[i]);
            send("导出 " + n + " @ " + exps[i].address);
        }
    }
    send("=== 共 " + hits.length + " 个 readPoint* 导出 ===");
    // 反汇编每个（前 25 条）
    for (var j=0;j<hits.length;j++) {
        send("--- " + hits[j].name + " ---");
        var p = hits[j].address;
        for (var k=0;k<25;k++) {
            try {
                var ins = Instruction.parse(p);
                send("  " + ins.mnemonic + " " + ins.opStr);
                p = ins.next;
            } catch(e){ send("  <?>"); p = p.add(1); }
        }
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
