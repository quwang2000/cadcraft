import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 28340
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll").base;
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    var n = 0;
    // readPoint3d onLeave：读 rdx 的 3 个 double（readPoint3d 读到的 A,B,C）
    Interceptor.attach(acdb.add(0x712b0), {
        onEnter: function(a){
            var ra = this.returnAddress;
            if (ra.compare(tch.add(0x4adec0)) < 0 || ra.compare(tch.add(0x4adf30)) >= 0) return;
            this.dst = a[1];  // rdx = 目标栈
        },
        onLeave: function(r){
            if (this.dst === undefined) return;
            if (++n > 6) return;
            try {
                var a = this.dst.readDouble(), b = this.dst.add(8).readDouble(), c = this.dst.add(0x10).readDouble();
                send("readPoint3d读到的(A,B,C)=("+a.toFixed(2)+","+b.toFixed(2)+","+c.toFixed(2)+")");
            } catch(e){ send("err "+e); }
        }
    });
    Interceptor.attach(tch.add(0x4adec0), {
        onEnter: function(a){ this.dst = a[3]; },
        onLeave: function(r){
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("  TDReadPoint3d位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
            } catch(e){}
        }
    });
    send("已 hook，等 180 秒。请【关闭并重新打开】 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
