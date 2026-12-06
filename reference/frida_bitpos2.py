import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(34540)
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll");
    // readPoint3d = MemoryDwgFiler::readPoint3d；hook 它读 X 的辅助函数 0x...461490，读 filer bit 偏移
    var rp = ptr("0x7ff9bc461490");
    var n=0;
    Interceptor.attach(rp, {
        onEnter: function(a){
            var f = a[0];  // rcx = filer
            try {
                var bitoff = f.add(0x30).readS32();
                var inbyte = f.add(0).readU8();
                send("["+(++n)+"] 读double bit偏移="+bitoff+" 字节内bit="+inbyte);
            } catch(e) { send("失败 "+e); }
        },
        onLeave: function(r){
            try {
                // 输出在 rdx（this 保存）
            } catch(e){}
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked 读double，等 180 秒。请关闭再重新打开图纸 ===")
    time.sleep(180)
    log("=== done ===")
main()
