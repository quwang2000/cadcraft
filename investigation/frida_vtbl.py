# -*- coding: utf-8 -*-
"""枚举 acdb24 的 AcDbDwgFiler vtable 槽位，用符号表反查函数名，定位 readBit/readByte/
readHandle/read2bits 等，并 hook 它们 dump 每次读取的 +0x40(字节索引)/+0x1b8(bitpos)。
目标：建「raw_data 连续位流 ↔ acdb24 双位流」映射表，打通精确读前导。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_vtbl.py"
重开大通湖触发，看到 vtable 符号行可 Ctrl+C 停。输出 -> frida_vtbl_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_vtbl_out.txt"
_f = open(OUT, "w", encoding="utf-8")

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s, flush=True)
    _f.write(s + "\n")
    _f.flush()

JS = r"""
'use strict';
const acdb = Process.enumerateModules().find(x => x.name.toLowerCase() === 'acdb24.dll')
    || Process.enumerateModules().find(x => x.name.toLowerCase() === 'acdb25.dll');
const kern = Process.enumerateModules().find(x => x.name.toLowerCase() === 'tch_kernal.arx');
if (!acdb || !kern) { send({type:'fatal', msg:'acdb/tch_kernal 未加载'}); }
else {
    const teb = kern.enumerateExports().find(s => s.name.includes('DwgInFields@TEntityBase'));
    const tebAddr = teb ? teb.address : null;

    let dumped = false;
    if (tebAddr) {
        Interceptor.attach(tebAddr, {
            onEnter(args) {
                if (dumped) return;
                dumped = true;
                const filer = args[1];
                const vtbl = filer.readPointer();
                send({type:'i', msg:'filer vtbl=' + vtbl.toString(16)});
                // 枚举 vtable 前 0x200 字节的槽位，反查符号名
                for (let off = 0; off < 0x200; off += 8) {
                    try {
                        const p = vtbl.add(off).readPointer();
                        if (p.isNull()) continue;
                        let name = '?';
                        try {
                            const sym = DebugSymbol.fromAddress(p);
                            if (sym && sym.name) name = sym.name;
                        } catch(e){}
                        send({type:'slot', off: off.toString(16), addr: p.toString(16), name: name});
                    } catch(e){}
                }
            }
        });
    }
}
send({type:'ready'});
"""

def main():
    device = frida.get_local_device()
    session = None
    try:
        session = device.attach("acad.exe")
    except frida.ProcessNotFoundError:
        for p in device.enumerate_processes():
            if "acad" in p.name.lower():
                session = device.attach(p.pid); break
    if session is None:
        log("找不到 acad.exe"); return
    log("attached pid", session.pid)
    script = session.create_script(JS)
    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']; t = p.get('type')
            if t == 'i': log("INFO  " + p['msg'])
            elif t == 'slot': log("  [%s] %s  %s" % (p['off'], p['addr'], p['name']))
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到 vtable 槽位行可 Ctrl+C 停。")
        elif msg.get('type') == 'error':
            log("JS错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    time.sleep(60)
    try: session.detach()
    except Exception: pass
    log("=== done ===")
    _f.close()

if __name__ == '__main__':
    main()
