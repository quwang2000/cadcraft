import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var hb=0;
    // ntdll 高频函数，验证 hook 实时工作
    var ntdll = Process.getModuleByName("ntdll.dll");
    var rtl = ntdll.findExportByName("RtlAllocateHeap");
    Interceptor.attach(rtl, { onEnter: function(a){ if (++hb<=3) send("[心跳 RtlAllocateHeap] 触发 "+hb); } });
    send("RtlAllocateHeap @ " + rtl);
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    log("=== 等 15 秒 ===")
    time.sleep(15)
    log("=== done ===")
main()
