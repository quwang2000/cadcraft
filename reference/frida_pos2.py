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
    var total = 0, nonzero = 0;
    Interceptor.attach(base.add(0x3a7520), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){
            total++;
            var t = this.th;
            try {
                var x = t.add(0x158).readDouble(), y = t.add(0x160).readDouble(), z = t.add(0x168).readDouble();
                if (x != 0 || y != 0 || z != 0) {
                    nonzero++;
                    if (nonzero <= 30)
                        send("非零#"+nonzero+" pos=("+x.toFixed(2)+","+y.toFixed(2)+","+z.toFixed(2)+") height@0x170="+t.add(0x170).readDouble().toFixed(3));
                }
            } catch(e) {}
        }
    });
    // 每 5 秒报一次统计
    setInterval(function(){ send("STAT total="+total+" 非零="+nonzero); }, 5000);
    send("已 hook dwgInFields。等 150 秒。请先点 UAC，再在天正里【关闭并重新打开】 _t5.dwg");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(150)
    log("=== done ===")
main()
