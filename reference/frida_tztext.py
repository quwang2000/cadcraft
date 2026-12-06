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
    var n=0;
    // TDbText::ExplodeOrDraw2d (0x39c850)：文字渲染入口，读 GetCenter(this+0x140)
    Interceptor.attach(base.add(0x39c850), {
        onEnter: function(a){ this.th = a[0]; },
        onLeave: function(r){ if (++n<=20) send("[TDbText::ExplodeOrDraw] this="+this.th); }
    });
    // GetCenter (0x7d540)：rcx=this-0x18，读 [rcx+0x158]=[this+0x140]
    Interceptor.attach(base.add(0x7d540), {
        onEnter: function(a){
            var t = a[0];
            send("[GetCenter] rcx="+t+" 位置[rcx+0x158]=("+
                t.add(0x158).readDouble().toFixed(1)+","+t.add(0x160).readDouble().toFixed(1)+","+t.add(0x168).readDouble().toFixed(1)+")");
        }
    });
    // SetCenter (0x86cb0)：写位置
    Interceptor.attach(base.add(0x86cb0), {
        onEnter: function(a){
            send("[SetCenter] this="+a[0]+" 写入=("+a[1].readDouble().toFixed(1)+","+a[1].add(8).readDouble().toFixed(1)+","+a[1].add(0x10).readDouble().toFixed(1)+")");
            send("  caller: "+Thread.backtrace(this.context,Backtracer.ACCURATE).slice(0,6).map(DebugSymbol.fromAddress).join(" <- "));
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked，等 120 秒。请在天正里点选一个天正多行文字（门窗说明）===")
    time.sleep(120)
    log("=== done ===")
main()
