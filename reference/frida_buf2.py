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
    var done = false;
    var lastPos = null;
    // readPoint3d onEnter：读 buffer[字节位置] 起的 32 字节 hex（明文）
    Interceptor.attach(acdb.add(0x712b0), {
        onEnter: function(a){
            if (done) return; done = true;
            var f = a[0];
            var buf = f.add(0x38).readPointer();
            var pos = f.add(0x40).readU32();
            var b14 = f.add(0x14).readU32();
            var s = "readPoint3d buf="+buf+" pos="+pos+" bit14="+b14+"\n明文buffer["+(pos-2)+".."+(pos+30)+"]: ";
            for (var i=0;i<32;i++) s += ("0"+buf.add(pos-2+i).readU8().toString(16)).slice(-2)+" ";
            send(s);
        }
    });
    // 同时读 TDReadPoint3d onLeave 的位置点值
    Interceptor.attach(tch.add(0x4adec0), {
        onEnter: function(a){ this.dst = a[3]; },
        onLeave: function(r){
            try {
                var x = this.dst.readDouble(), y = this.dst.add(8).readDouble(), z = this.dst.add(0x10).readDouble();
                send("位置点=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+")");
            } catch(e){}
        }
    });
    send("已 hook，等 180 秒。请重新打开 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
