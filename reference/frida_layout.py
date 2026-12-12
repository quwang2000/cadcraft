import frida, sys
OUT = r"E:\my soft\CADCraft\reference\frida_layout_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1])
    session = frida.attach(pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    // Layout2Wcs = 0x49ff30（this=rcx, 输出CString=rdx, r8d, r9d）
    var lay = base.add(0x49ff30);
    var cnt = 0;
    Interceptor.attach(lay, {
        onEnter: function(a) {
            this.out = a[1];  // rdx = 输出 CString 指针
            this.r8 = a[2].toInt32(); this.r9 = a[3].toInt32();
        },
        onLeave: function(ret) {
            cnt++;
            if (cnt > 10) return;
            try {
                var p = this.out;
                // CString: 前 8 字节可能是 data 指针，或内联 buffer（<=15 字符 SSO）
                var d = p.readPointer();
                var len = p.add(8).readU32();
                var s = "";
                // 读 data 指针指向的 UTF-16
                if (d && !d.isNull() && d.compare(ptr("0x10")) > 0) {
                    for (var i=0;i<20 && i<len;i++) { var u=d.add(i*2).readU16(); if(u==0)break; s+=String.fromCharCode(u); }
                }
                send("[LayoutWcs#" + cnt + "] r8=" + this.r8 + " r9=" + this.r9 + " 输出CString=" + p + " dataPtr=" + d + " len=" + len + " => " + JSON.stringify(s));
                // 也读输出对象的原始 32 字节 hex
                var hex = "";
                for (var i=0;i<32;i++) { hex += ("0"+p.add(i).readU8().toString(16)).slice(-2)+" "; }
                send("  原始字节: " + hex);
            } catch(e){ send("[LayoutWcs#" + cnt + "] err " + e); }
        }
    });
    send("已 hook Layout2Wcs，等 300 秒。请重新打开图纸。");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    import time; time.sleep(300)
    log("=== done ===")
main()
