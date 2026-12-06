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
    // 读 filer vtable[0x1a8]（readPoint3d 地址），反汇编它
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    var hooked = false;
    Interceptor.attach(tch.add(0x4adec0), {
        onEnter: function(a){
            if (hooked) return;
            hooked = true;
            var fil = a[2];  // r8 = filer
            var vt = fil.readPointer();  // filer vtable
            var rp3d = vt.add(0x1a8).readPointer();  // readPoint3d 函数地址
            var modName = Process.findModuleByAddress(rp3d);
            send("readPoint3d = " + rp3d + " 模块=" + (modName ? modName.name : "?"));
            // 反汇编 readPoint3d 前 40 条
            var p = rp3d;
            for (var i=0;i<40;i++) {
                try {
                    var ins = Instruction.parse(p);
                    send("  " + ins.mnemonic + " " + ins.opStr);
                    p = ins.next;
                } catch(e){ send("  <?>"); p = p.add(1); }
            }
        }
    });
    send("已 hook TDReadPoint3d，等 60 秒。请重新打开 _t5.dwg（触发一次即可）");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(60)
    log("=== done ===")
main()
