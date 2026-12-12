import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_ver2_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    session = frida.attach(pid)
    log("=== 已 attach pid=%d ===" % pid)
    script = session.create_script(r'''
    var base = Process.getModuleByName("tch_kernal.arx").base;
    send("base=" + base);
    // 版本全局变量 [0x1c98de6c]，运行时 = base + (0x1c98de6c - 0x1c000000)
    var ver_addr = base.add(0x98de6c);
    try { send("版本全局[0x1c98de6c] = " + ver_addr.readU32()); } catch(e){ send("读版本 err " + e); }
    // 计数器 [0x1c98e490]
    var cnt_addr = base.add(0x98e490);
    try { send("计数器[0x1c98e490] = " + cnt_addr.readU32()); } catch(e){}
    // 全局 [0x1c9a1e1c] (byte@+0x120 的源)
    var g_addr = base.add(0x9a1e1c);
    try { send("全局[0x1c9a1e1c] = " + g_addr.readU8()); } catch(e){}
    send("done");
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(3)
main()
