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
    var n = 0;
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(a){
            if (++n > 12) return;
            var fil = a[2];  // r8 = filer
            var dst = a[3];  // r9 = 目标位置点
            // 读 filer 的字段（指针/整数），找 buffer base 和当前字节指针
            var s = "["+n+"] filer="+fil;
            for (var o=0x10; o<=0x48; o+=8) {
                try { s += " ["+o.toString(16)+"]="+fil.add(o).readPointer(); } catch(e) { s += " ["+o.toString(16)+"]=?"; }
            }
            send(s);
            this.dst = dst;
        },
        onLeave: function(r){
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("    位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
            } catch(e){}
        }
    });
    send("已 hook TDReadPoint3d，等 150 秒。请重新打开 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(150)
    log("=== done ===")
main()
