# -*- coding: utf-8 -*-
"""精确读前导攻坚：hook TEntityBase::DwgInFields 入口，dump 入口 filer 位位置(重组流) +
readByte 读的 version/field_version 字节。定死 common data 之后是 proxy fields 还是直接
TEntityBase，以及墙/文字/散水各实体的入口位位置差异(visual edge handle 8bit)。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_preamble.py"
重开大通湖触发，看到行可 Ctrl+C 停。输出 -> frida_preamble_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_preamble_out.txt"
_f = open(OUT, "w", encoding="utf-8")

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s, flush=True)
    _f.write(s + "\n")
    _f.flush()

JS = r"""
'use strict';
const m = Process.enumerateModules().find(x => x.name.toLowerCase() === 'tch_kernal.arx');
if (!m) { send({type:'fatal', msg:'tch_kernal.arx 未加载'}); }
else {
    const base = m.base;
    send({type:'i', msg:'base=' + base.toString(16)});
    const find = (kw) => {
        const e = m.enumerateExports().find(s => s.name.includes(kw));
        return e ? e.address : null;
    };
    const teb = find('DwgInFields@TEntityBase');
    send({type:'i', msg:'TEntityBase::DwgInFields = ' + (teb ? teb.toString(16) : '?')});

    // hook TEntityBase::DwgInFields 入口：dump filer 位位置 + this 指针
    if (teb) {
        Interceptor.attach(teb, {
            onEnter(args) {
                const filer = args[1];  // rdx = filer
                const bp = filer.add(0x1b8).readU64();
                send({type:'teb', thisp: args[0].toString(), bp: bp.toString()});
            }
        });
    }

    // hook filer readByte(0x158)：读 version / field_version 字节。在 TEntityBase 入口拿 filer。
    let hooked = false;
    if (teb) {
        Interceptor.attach(teb, {
            onEnter(args) {
                if (hooked) return;
                hooked = true;
                const filer = args[1];
                const vtbl = filer.readPointer();
                const rb = vtbl.add(0x158).readPointer();
                send({type:'i', msg:'filer vtbl=' + vtbl.toString(16) + ' readByte@' + rb.toString(16)});
                Interceptor.attach(rb, {
                    onEnter(a){ this.out = a[1]; this.bp = a[0].add(0x1b8).readU64(); },
                    onLeave(ret){ try { send({type:'byte', v:this.out.readU8(), bp:this.bp.toString()}); } catch(e){} }
                });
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
            elif t == 'teb': log("TEB   入口 thisp=%s bitpos=%s" % (p['thisp'], p['bp']))
            elif t == 'byte': log("  readByte = %d bitpos=%s" % (p['v'], p['bp']))
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到 TEB 行可 Ctrl+C 停。")
        elif msg.get('type') == 'error':
            log("JS错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    time.sleep(180)
    try: session.detach()
    except Exception: pass
    log("=== done ===")
    _f.close()

if __name__ == '__main__':
    main()
