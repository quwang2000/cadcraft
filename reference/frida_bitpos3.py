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
    var acdb = Process.getModuleByName("acdb24.dll");
    var rp3d = acdb.base.add(0x712b0);  // AcDbMemoryDwgFiler::readPoint3d
    var n = 0;
    Interceptor.attach(rp3d, {
        onEnter: function(a){
            if (++n > 8) return;
            var f = a[0];  // rcx = filer
            var b10 = f.add(0x10).readPointer();  // buffer base
            var b14 = f.add(0x14).readU32();       // bit_shift
            var b40 = f.add(0x40).readU32();       // 当前字节位置
            var b28 = f.add(0x28).readPointer();   // ?
            send("["+n+"] buf_base="+b10+" bit_shift="+b14+" 字节位置="+b40+" [28]="+b28);
        }
    });
    send("已 hook readPoint3d，等 150 秒。请重新打开 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done ===")
main()
