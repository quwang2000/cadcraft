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
    Interceptor.attach(acdb.add(0x712b0), {
        onEnter: function(a){
            if (++n > 3) return;
            var f = a[0];
            var buf = f.add(0x38).readPointer();
            var pos = f.add(0x40).readU32();
            var b10 = f.add(0x10).readU32();
            var s = "readPoint3d#"+n+" buf="+buf+" pos="+pos+" bit10="+b10+"\n明文buffer["+(pos-4)+".."+(pos+48)+"]:\n";
            for (var i=0;i<52;i++) {
                s += ("0"+buf.add(pos-4+i).readU8().toString(16)).slice(-2) + " ";
                if ((i+1)%16==0) s += "\n";
            }
            send(s);
        }
    });
    Interceptor.attach(tch.add(0x4adec0), {
        onEnter: function(a){ this.dst = a[3]; },
        onLeave: function(r){
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("  位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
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
