import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    // hook 0x7ff9bc461490（读 double）：rcx=filer，读 [rcx+0x30]=bit偏移 [rcx+0x28]=数据指针 [rcx]=字节内偏移
    var rp = ptr("0x7ff9bc461490");
    var n=0;
    Interceptor.attach(rp, {
        onEnter: function(a){
            var f = a[0];  // rcx = filer
            try {
                var bitoff = f.add(0x30).readS32();
                var inbyte = f.add(0).readU8();
                send("["+(++n)+"] 读double: bit偏移="+bitoff+" 字节内="+inbyte+" 数据指针="+f.add(0x28).readPointer());
            } catch(e) { send("读失败 "+e); }
        },
        onLeave: function(r){
            try {
                var out = this.out;
                // rdx = 输出，onEnter 存
            } catch(e){}
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked 读double，等 120 秒。请重新打开图纸 ===")
    time.sleep(120)
    log("=== done ===")
main()
