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
    // readPoint3d：只记录 TDReadPoint3d 调用的（returnAddress 落在 0x4adec0 函数内）
    Interceptor.attach(acdb.add(0x712b0), {
        onEnter: function(a){
            var ra = this.returnAddress;
            var tchStart = tch.add(0x4adec0), tchEnd = tch.add(0x4adf30);
            if (ra.compare(tchStart) >= 0 && ra.compare(tchEnd) < 0) {
                if (++n > 6) return;
                var f = a[0];
                var buf = f.add(0x38).readPointer();
                var pos = f.add(0x40).readU32();
                var s = "TDReadPoint3d调用readPoint3d#"+n+" ra="+ra+" buf="+buf+" pos="+pos+"\n明文: ";
                for (var i=0;i<40;i++) s += ("0"+buf.add(pos+i).readU8().toString(16)).slice(-2)+" ";
                send(s);
            }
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
