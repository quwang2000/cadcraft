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
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    var acdb = Process.getModuleByName("acdb24.dll").base;
    var n = 0;
    // readPoint3d：读 filer 的 bit position
    Interceptor.attach(acdb.add(0x712b0), {
        onEnter: function(a){
            var f = a[0];
            try {
                var b10 = f.add(0x10).readU32();   // bit_shift / bit 位置
                var b14 = f.add(0x14).readU32();   // bit_shift
                var b38 = f.add(0x38).readPointer(); // buffer base
                var b40 = f.add(0x40).readU32();   // 当前字节位置
                send("readPoint3d# 字节位置="+b40+" bit10="+b10+" bit14="+b14+" buf="+b38);
            } catch(e){ send("readPoint3d# err "+e); }
        }
    });
    // TDReadPoint3d onLeave：读位置点值
    Interceptor.attach(tch.add(0x4adec0), {
        onEnter: function(a){ this.dst = a[3]; },
        onLeave: function(r){
            if (++n > 20) return;
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("  ["+n+"] 位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
            } catch(e){}
        }
    });
    send("已 hook readPoint3d+TDReadPoint3d，等 180 秒。请【再次关闭并重新打开】 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
