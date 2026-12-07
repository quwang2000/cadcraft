import frida, time, sys
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 28340
    try:
        session = frida.attach(pid)
    except Exception as e:
        log("attach 失败: %s" % e); return
    script = session.create_script(r'''
    var acdb = Process.getModuleByName("acdb24.dll").base;
    // 掩码表地址 = 0x714d2 指令的 rip(0x714d9) + 0xb665af
    var mask = acdb.add(0xbd7a88);
    var s = "掩码表(0xbd7a88): ";
    for (var i=0;i<32;i++) s += ("0"+mask.add(i).readU8().toString(16)).slice(-2)+" ";
    send(s);
    // 按 4 字节打印掩码表[bit_shift]
    for (var k=0;k<8;k++) {
        send("  掩码["+k+"] = 0x" + mask.add(k*4).readU32().toString(16));
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(6)
    log("=== done ===")
main()
