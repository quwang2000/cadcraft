import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    function rdPt(a){ try{return "("+a.readDouble().toFixed(1)+","+a.add(8).readDouble().toFixed(1)+","+a.add(0x10).readDouble().toFixed(1)+")";}catch(e){return "(unread)";} }
    function rdPos(p){ try{return "pos=("+p.add(0x158).readDouble().toFixed(1)+","+p.add(0x160).readDouble().toFixed(1)+","+p.add(0x168).readDouble().toFixed(1)+")";}catch(e){return "pos=(unread)";} }
    var n=0;
    Interceptor.attach(base.add(0x7d540), { onEnter:function(a){ if(++n<=60) send("[GetLocation] this="+a[0]+" "+rdPos(a[0])); } });
    Interceptor.attach(base.add(0x86cb0), { onEnter:function(a){ send("[SetLocation] this="+a[0]+" 写入="+rdPt(a[1])); send("  caller: "+Thread.backtrace(this.context,Backtracer.ACCURATE).slice(0,10).map(DebugSymbol.fromAddress).join(" <- ")); } });
    Interceptor.attach(base.add(0x3a71b0), { onEnter:function(a){ send("[TBaseGetLocation] this="+a[0]+" "+rdPos(a[0])); } });
    Interceptor.attach(base.add(0x3a71f0), { onEnter:function(a){ send("[TBaseSetLocation] this="+a[0]+" 点="+rdPt(a[1])); send("  caller: "+Thread.backtrace(this.context,Backtracer.ACCURATE).slice(0,10).map(DebugSymbol.fromAddress).join(" <- ")); } });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked 等 90 秒，请滚轮缩放 ===")
    time.sleep(90)
    log("=== done ===")
main()
