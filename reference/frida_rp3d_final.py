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
    var done = false;
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(a){
            if (done) return; done = true;
            var fil = a[2];
            var vt = fil.readPointer();  // filer vtable
            var rp3d = vt.add(0x1a8).readPointer();  // readPoint3d 实际地址
            var m = Process.findModuleByAddress(rp3d);
            send("filer="+fil+" vtable="+vt+" readPoint3d="+rp3d+" 模块="+(m?m.name:"?"));
            var off = m ? rp3d.sub(m.base) : null;
            send("  模块内偏移="+(off?off.toString(16):"?"));
            // 反汇编 readPoint3d 前 50 条
            var p = rp3d;
            for (var i=0;i<50;i++) {
                try {
                    var ins = Instruction.parse(p);
                    send("  " + ins.mnemonic + " " + ins.opStr);
                    p = ins.next;
                } catch(e){ send("  <?>"); p = p.add(1); }
            }
        }
    });
    send("已 hook，等 150 秒。请重新打开 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(150)
    log("=== done ===")
main()
