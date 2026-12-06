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
    function dbl(p,o){ try{return p.add(o).readDouble().toFixed(2);}catch(e){return "?";} }
    var n = 0;
    // hook TDbText::dwgInFields (0x3a7520)：onLeave 读位置点 this+0x158/0x160/0x168
    Interceptor.attach(base.add(0x3a7520), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){
            if (++n > 200) return;
            var t = this.th;
            var x = dbl(t, 0x158), y = dbl(t, 0x160), z = dbl(t, 0x168);
            // 只打印位置点非零的（标注文字）
            if (x != "0.00" || y != "0.00" || z != "0.00") {
                send("["+n+"] 位置点非零 this="+t+" pos=("+x+","+y+","+z+")  height@0x170="+dbl(t,0x170));
            }
        }
    });
    send("已 hook dwgInFields，等 180 秒。请在天正里【关闭并重新打开】 _t5.dwg 触发反序列化");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(180)
    log("=== done，共 hook " + str(n) if False else "=== done ===")
main()
