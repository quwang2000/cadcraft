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
    Interceptor.attach(base.add(0x4adec0), {  // TDReadPoint3d
        onEnter: function(a){
            var filer = a[2];  // r8
            try {
                var vt = filer.readPointer();
                var rp = vt.add(0x1a8).readPointer();
                var m = Process.findModuleByAddress(rp);
                send("["+(++n)+"] readPoint3d @ "+rp+" ("+(m?m.name:"?")+") 输出点="+a[3]);
                // 反汇编 readPoint3d 前 30 条
                var ins = Instruction.parse(rp);
                for (var i=0;i<30;i++) { send("  "+ins.mnemonic+" "+ins.opStr); ins = Instruction.parse(ins.next); }
            } catch(e) { send("读 vtable 失败: "+e); }
        },
        onLeave: function(r){
            var out = this.out;
            if (out) {
                try { send("  位置点值=("+out.readDouble().toFixed(1)+","+out.add(8).readDouble().toFixed(1)+","+out.add(0x10).readDouble().toFixed(1)+")"); } catch(e){}
            }
        }
    });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== hooked TDReadPoint3d，等 120 秒。请关闭再重新打开 _t5.dwg ===")
    time.sleep(120)
    log("=== done ===")
main()
