import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_ver3_out.txt"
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
    var ver_addr = base.add(0x98de6c);
    var dwi = findExp("dwgInFields@TDbSheet@@UEAA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z");
    send("dwgInFields = " + (dwi ? dwi.sub(base) : "null"));
    if (dwi) Interceptor.attach(dwi, {
        onEnter:function(a){ send("[dwgIn 进入] 版本[0x1c98de6c]=" + ver_addr.readU32() + " this=" + a[0]); },
        onLeave:function(ret){ send("[dwgIn 离开] 版本[0x1c98de6c]=" + ver_addr.readU32()); }
    });
    // 也 hook TEntityBase::DwgOutFields 入口看版本（如果有保存）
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
