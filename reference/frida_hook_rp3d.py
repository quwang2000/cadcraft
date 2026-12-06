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
    // TDReadPoint3d(0x4adec0)：rcx=版本, edx=类型, r8=filer, r9=目标(位置点)
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(a){
            this.dst = a[3];   // r9 = 目标
            this.ver = a[0];   // rcx = 版本
            this.fil = a[2];   // r8 = filer
        },
        onLeave: function(r){
            if (++n > 15) return;
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("["+n+"] 版本="+this.ver.toInt32()+" 目标位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
            } catch(e){ send("["+n+"] err "+e); }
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
