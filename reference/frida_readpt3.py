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
    function rdPt(a){ try{return "("+a.readDouble().toFixed(2)+","+a.add(8).readDouble().toFixed(2)+","+a.add(0x10).readDouble().toFixed(2)+")";}catch(e){return "(unread)";} }
    var n=0;
    // TDbText::dwgInFields onLeave：读 this+0x158/160/168（位置点）
    Interceptor.attach(base.add(0x3a7520), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){ if (++n<=30) send("[dwgInFields] this="+this.th+" 位置点 this+0x158="+rdPt(this.th.add(0x158))); }
    });
    // TDReadPoint3d onLeave：读 out 三个 double（注意内部重排 Y/X/Z）
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(a){ this.out = a[3]; },
        onLeave: function(r){ if (n<=30) send("[TDReadPoint3d] out="+this.out+" 读点="+rdPt(this.out)); }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked，等 120 秒。请关闭当前图纸再重新打开 _t5.dwg ===")
    time.sleep(120)
    log("=== done ===")
main()
