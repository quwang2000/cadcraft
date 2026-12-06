import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    // 枚举 acdb24.dll 里和 database/iterator/host 相关的导出
    var acdb = Process.getModuleByName("acdb24.dll");
    var exps = acdb.enumerateExports();
    var kw = ["workingDatabase","acdbHostApplicationServices","getBlockTable","newIterator","blockTableRecord","modelSpace","getBlockTableRecordId"];
    var hit = 0;
    for (var i=0;i<exps.length && hit<60;i++) {
        var n = exps[i].name;
        for (var k=0;k<kw.length;k++) {
            if (n.indexOf(kw[k])>=0) { send(n + " @ " + exps[i].address); hit++; break; }
        }
    }
    send("=== 枚举 acad.exe 的 aced 导出 ===");
    var acad = Process.getModuleByName("acad.exe");
    var ex2 = acad.enumerateExports();
    var hit2 = 0;
    for (var i=0;i<ex2.length && hit2<40;i++) {
        var n = ex2[i].name;
        if (n.indexOf("acedCommand")>=0 || n.indexOf("acedRegen")>=0 || n.indexOf("acedRedraw")>=0 || n.indexOf("acdbHostApplication")>=0) {
            send(n + " @ " + ex2[i].address); hit2++;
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
