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
    // 读 double 辅助函数（acdb24 MemoryDwgFiler）：rcx=filer，[rcx+0x30]=bit偏移 [rcx]=字节内偏移 [rcx+0x28]=数据指针；rdx=输出double
    var rd = ptr("0x7ff9bc461490");
    Interceptor.attach(rd, {
        onEnter: function(a){
            var f = a[0]; var out = a[1];
            this.f = f; this.out = out;
            try {
                send("["+(++n)+"] 读double bit偏移="+f.add(0x30).readS32()+" 字节内="+f.add(0).readU8()+" 数据="+f.add(0x28).readPointer());
            } catch(e){ send("失败 "+e); }
        },
        onLeave: function(r){
            try { send("  读出 double 值="+this.out.readDouble().toFixed(2)); } catch(e){}
        }
    });
    // TDReadPoint3d onLeave 读位置点
    Interceptor.attach(base.add(0x4adec0), {
        onEnter: function(a){ this.out = a[3]; },
        onLeave: function(r){
            try { send("  [TDReadPoint3d] 位置点=("+this.out.readDouble().toFixed(1)+","+this.out.add(8).readDouble().toFixed(1)+","+this.out.add(0x10).readDouble().toFixed(1)+")"); } catch(e){}
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked，等 180 秒。请关闭再重新打开图纸 ===")
    time.sleep(180)
    log("=== done ===")
main()
