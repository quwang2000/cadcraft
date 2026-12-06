import frida, time
OUT = r"E:\my soft\CADCraft\reference\frida_out.txt"
def log(s):
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")
def main():
    open(OUT, "w").close()
    session = frida.attach(20392)
    script = session.create_script(r'''
    var mod = Process.getModuleByName("tch_kernal.arx");
    var base = mod.base;
    send("base=" + base);
    // 反汇编 TDbText::ExplodeOrDraw2d (0x39c850)，找 GetCenter(0x7d540) 调用和位置获取
    var a = base.add(0x39c850);
    send("=== TDbText::ExplodeOrDraw2d 反汇编（找 0x7d540 GetCenter 调用）===");
    var ins = Instruction.parse(a);
    for (var i=0;i<200;i++) {
        var s = ins.mnemonic + " " + ins.opStr;
        // 标记 call 0x7d540（GetCenter）
        if (s.indexOf("7d540") >= 0) s = ">>> " + s + "  <== GetCenter(读+0x158)";
        send(ins.address.sub(base).toString(16).padStart(6,'0') + ": " + s);
        ins = Instruction.parse(ins.next);
    }
    // 同时 hook 位置读写（做法标注点选）
    send("=== hook 位置读写 ===");
    function rdPt(a){ try{return "("+a.readDouble().toFixed(1)+","+a.add(8).readDouble().toFixed(1)+","+a.add(0x10).readDouble().toFixed(1)+")";}catch(e){return "(unread)";} }
    function rdPos(p){ try{return "pos=("+p.add(0x158).readDouble().toFixed(1)+","+p.add(0x160).readDouble().toFixed(1)+","+p.add(0x168).readDouble().toFixed(1)+")";}catch(e){return "pos=(unread)";} }
    Interceptor.attach(base.add(0x7d540), { onEnter:function(a){ send("[GetLocation] this="+a[0]+" "+rdPos(a[0])); } });
    Interceptor.attach(base.add(0x86cb0), { onEnter:function(a){ send("[SetLocation] this="+a[0]+" 写入="+rdPt(a[1])); } });
    ''')
    def on_msg(msg, data):
        if msg['type']=='send': log(msg['payload'])
        else: log(str(msg))
    script.on('message', on_msg)
    script.load()
    time.sleep(45)
    log("=== done ===")
main()
