# -*- coding: utf-8 -*-
"""轴号定位实测：枚举 tch_kernal 里 Axis/轴号 相关符号，hook dwgInFields 读位置点(圆心)。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_axis.py"
重开大通湖触发。输出 -> frida_axis_out.txt
"""
import sys, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_axis_out.txt"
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
    send({type:'i', msg:'kern=' + kern.path});
    // 枚举 Axis/轴号 相关导出符号
    const syms = kern.enumerateExports().filter(s => /axis|Axis|AXIS/i.test(s.name));
    send({type:'i', msg:'Axis 相关符号数=' + syms.length});
    for (const s of syms.slice(0, 40)) {
        send({type:'sym', name: s.name, addr: s.address.toString(16)});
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
            elif t == 'sym': log("  SYM %s = %s" % (p['name'], p['addr']))
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。看到符号可 Ctrl+C 停。")
        elif msg.get('type') == 'error':
            log("JS错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    time.sleep(30)
    try: session.detach()
    except Exception: pass
    log("=== done ===")
    _f.close()

if __name__ == '__main__':
    main()
