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
    // GetCenter(0x7d540)：rcx=this-0x18，读 [rcx+0x158]=[this+0x140]。打印 this 和读到的位置
    Interceptor.attach(base.add(0x7d540), {
        onEnter: function(a){
            if (++n > 40) return;
            var t = a[0];  // rcx = this-0x18
            send("["+n+"] GetCenter rcx="+t+" 读[rcx+0x158]="+
                (t.add(0x158).readDouble()).toFixed(1)+","+
                (t.add(0x160).readDouble()).toFixed(1)+","+
                (t.add(0x168).readDouble()).toFixed(1));
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked GetCenter，等 90 秒。请缩放/REGEN/点选文字 ===")
    time.sleep(90)
    log("=== done ===")
main()
