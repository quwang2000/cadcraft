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
        log("attach 失败: %s" % e)
        return
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    var n = 0;
    function show(label, t) {
        try {
            var x = t.add(0x158).readDouble(), y = t.add(0x160).readDouble(), z = t.add(0x168).readDouble();
            send("["+label+"] this="+t+" pos=("+x.toFixed(1)+","+y.toFixed(1)+","+z.toFixed(1)+")");
        } catch(e) { send("["+label+"] err " + e); }
    }
    // GetLocation (0x7d540)：rcx=this，读 this+0x158/0x160/0x168
    Interceptor.attach(base.add(0x7d540), {
        onEnter: function(a){ if (++n <= 100) show("GetLocation", a[0]); }
    });
    // SetLocation (0x86cb0)：rcx=this(rbx)，rdx=输入点(rdi)
    Interceptor.attach(base.add(0x86cb0), {
        onEnter: function(a){
            if (n > 100) return;
            n++;
            try {
                var pt = a[1];
                send("[SetLocation] this="+a[0]+" 输入点=("+pt.readDouble().toFixed(1)+","+pt.add(8).readDouble().toFixed(1)+","+pt.add(0x10).readDouble().toFixed(1)+")");
            } catch(e){ send("[SetLocation] err "+e); }
        }
    });
    // TBaseGetLocation (0x3a71b0)：尾调 GetLocation，rcx=this
    Interceptor.attach(base.add(0x3a71b0), {
        onEnter: function(a){ if (n <= 100) { n++; show("TBaseGetLocation", a[0]); } }
    });
    send("已 hook GetLocation/SetLocation/TBaseGetLocation，等 120 秒。请在天正里【点选】几个标注文字（尺寸/门窗编号/标高）");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(120)
    log("=== done ===")
main()
