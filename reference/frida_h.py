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
    // TDReadDouble(0x4ad4a0)：rcx=版本 edx=类型 r8=filer r9=输出double指针. onLeave 读输出值
    Interceptor.attach(base.add(0x4ad4a0), {
        onEnter: function(a){ this.out = a[3]; },
        onLeave: function(r){
            if (++n > 40) return;
            try { send("["+n+"] TDReadDouble out="+this.out+" 值="+this.out.readDouble().toFixed(4)); }
            catch(e){ send("读失败"); }
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked TDReadDouble，等 120 秒。请关闭再重新打开图纸 ===")
    time.sleep(120)
    log("=== done ===")
main()
