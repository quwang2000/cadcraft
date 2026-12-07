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
            var ra = this.returnAddress;
            if (ra.compare(tch.add(0x4adec0)) < 0 || ra.compare(tch.add(0x4adf30)) >= 0) return;
            if (++n > 2) return;
            var f = a[0];
            var p28 = f.add(0x28).readPointer();  // 读 double 的字节指针
            var p38 = f.add(0x38).readPointer();  // 读标记的 buffer
            var p40 = f.add(0x40).readU32();      // 字节位置
            var p10 = f.add(0x10).readU32();      // bit_shift
            var s = "["+n+"] p28="+p28+" p38="+p38+" 字节位置="+p40+" bit_shift="+p10+"\n";
            s += "  [0x28]字节: ";
            for (var i=0;i<24;i++) s += ("0"+p28.add(i).readU8().toString(16)).slice(-2)+" ";
            s += "\n  [0x38]字节: ";
            for (var i=0;i<24;i++) s += ("0"+p38.add(p40+i).readU8().toString(16)).slice(-2)+" ";
            send(s);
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
