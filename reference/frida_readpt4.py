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
    // dwgInFields onLeave：读 this+0x138..0x170 的 double，找实际位置点
    Interceptor.attach(base.add(0x3a7520), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){
            if (++n > 12) return;
            var t = this.th;
            send("["+n+"] this="+t+" 0x138="+dbl(t,0x138)+" 0x140="+dbl(t,0x140)+" 0x148="+dbl(t,0x148)+" 0x150="+dbl(t,0x150)+" 0x158="+dbl(t,0x158)+" 0x160="+dbl(t,0x160)+" 0x168="+dbl(t,0x168)+" 0x170="+dbl(t,0x170));
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked，等 120 秒。请再次关闭并重新打开图纸 ===")
    time.sleep(120)
    log("=== done ===")
main()
