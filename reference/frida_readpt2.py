import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    var n = 0;
    // TDReadPoint3d: rcx=版本 edx=类型 r8=filer r9=out(点). onLeave 读 out 三个 double
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(args) { this.out = args[3]; },
        onLeave: function(ret) {
            if (++n > 40) return;
            try {
                var x = this.out.readDouble();
                var y = this.out.add(8).readDouble();
                var z = this.out.add(0x10).readDouble();
                send("[TDReadPoint3d] out=" + this.out + " 位置点=(" + x.toFixed(2) + ", " + y.toFixed(2) + ", " + z.toFixed(2) + ")");
            } catch(e) { send("读失败 " + e); }
        }
    });
    // 同时读 TDbText 的 fixed[0]=X 和 tail 大数 Y（对照）
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked TDReadPoint3d，等 120 秒。请关闭并重新打开 _t5.dwg ===")
    time.sleep(120)
    log("=== done ===")
main()
