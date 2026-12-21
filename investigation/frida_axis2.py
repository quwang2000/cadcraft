# -*- coding: utf-8 -*-
"""轴号圆心实测：hook TDbAxisLabelSet 的 dwgInFields(vtable+0x78)，onLeave 读 this 内存找位置点。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_axis2.py"
重开大通湖触发。输出 -> frida_axis2_out.txt
"""
import sys, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_axis2_out.txt"
_f = open(OUT, "w", encoding="utf-8")

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s, flush=True)
    _f.write(s + "\n")
    _f.flush()

JS = r"""
'use strict';
const kern = Process.enumerateModules().find(x => x.name.toLowerCase() === 'tch_kernal.arx');
if (!kern) { send({type:'fatal', msg:'tch_kernal 未加载'}); }
else {
    const base = kern.base;
    // TDbAxisLabelSet 的 AcDbEntity vtable（RVA 17de380），dwgInFields 是 AcDbEntity::dwgInFields
    // 虚函数（vtable 槽位 0x78，之前 frida 定死 AcDbEntity::dwgInFields 是 thunk jmp [vtable+0x78]）。
    const vtbl = base.add(0x17de380);
    send({type:'i', msg:'TDbAxisLabelSet AcDbEntity vtable=' + vtbl.toString(16)});
    const dwgIn = vtbl.add(0x78).readPointer();
    send({type:'i', msg:'dwgInFields(vtable+0x78)=' + dwgIn.toString(16)});

    Interceptor.attach(dwgIn, {
        onEnter(a) { this.t = a[0]; },
        onLeave(ret) {
            try {
                const t = this.t;
                // dump this 内存前 0x200 字节里的 double（8 字节对齐），找坐标（>2000 且 <1e7）
                let vals = [];
                for (let off = 0; off < 0x200; off += 8) {
                    const v = t.add(off).readDouble();
                    if (Number.isFinite(v) && Math.abs(v) > 2000 && Math.abs(v) < 1e7) {
                        vals.push('+0x' + off.toString(16) + '=' + v.toFixed(1));
                    }
                }
                send({type:'axis', thisp: t.toString(), vals: vals.join(' ')});
            } catch(e) {}
        }
    });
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
            elif t == 'axis': log("AXIS %s  %s" % (p['thisp'], p['vals']))
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到 AXIS 行可 Ctrl+C 停。")
        elif msg.get('type') == 'error':
            log("JS错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    time.sleep(120)
    try: session.detach()
    except Exception: pass
    log("=== done ===")
    _f.close()

if __name__ == '__main__':
    main()
