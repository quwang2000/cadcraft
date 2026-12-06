import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    function dbl(p,o){ try{return p.add(o).readDouble().toFixed(1);}catch(e){return "?";} }
    var n=0;
    // TDbText::dwgInFields onLeave：读 this+0x130..0x190 的 double，找 WCS 坐标
    Interceptor.attach(base.add(0x3a7520), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){
            if (++n > 12) return;
            var t = this.th;
            var s = "["+n+"] this="+t+"\n";
            for (var o=0x130; o<=0x190; o+=8) {
                s += "  0x"+o.toString(16)+"="+dbl(t,o)+" ";
            }
            send(s);
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked，等 120 秒。请关闭再重新打开 _t5.dwg ===")
    time.sleep(120)
    log("=== done ===")
main()
