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
    var tch = Process.getModuleByName("tch_kernal.arx").base;
    // 反汇编 0x4a4220，用绝对地址 + findModuleByAddress 找 call 目标
    var a = tch.add(0x4a4220);
    for (var i=0;i<20;i++) {
        try {
            var ins = Instruction.parse(a);
            var off = ins.address.sub(tch).toString(16);
            var extra = "";
            if (ins.mnemonic==="call") {
                var tgt = ins.operands[0].value;  // 绝对地址
                var m = Process.findModuleByAddress(tgt);
                extra = "  -> " + tgt + " 模块=" + (m?m.name:"?") + " 偏移=" + (m?tgt.sub(m.base).toString(16):"?");
            }
            send("  " + off + ": " + ins.mnemonic + " " + ins.opStr + extra);
            a = ins.next;
        } catch(e){ send("  <?>"); a = a.add(1); }
    }
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(8)
    log("=== done ===")
main()
