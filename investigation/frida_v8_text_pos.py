# -*- coding: utf-8 -*-
"""V8 文字位置点 Frida 实测（修正版）：动态枚举符号找 dwgInFields 正确地址，
hook TEntityBase::DwgInFields 拿 filer，hook readPoint3d(vtable 0x1a8) dump 位置点返回值。

用法（管理员终端，AutoCAD 2022/2025 + 天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_v8_text_pos.py"
然后在天正里重开大通湖建筑物.dwg 触发读取，120 秒自动 dump。
输出 -> frida_v8_text_pos_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_v8_text_pos_out.txt"
buf = io.StringIO()

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s); buf.write(s + "\n")

def flush():
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(buf.getvalue())

JS = r"""
'use strict';
const m = Process.enumerateModules().find(x => x.name.toLowerCase() === 'tch_kernal.arx');
if (!m) { send({type:'fatal', msg:'tch_kernal.arx 未加载，先在天正里开一张图'}); }
else {
    const base = m.base;
    send({type:'i', msg:'module=' + m.path});
    send({type:'i', msg:'base=' + base.toString(16)});

    // 动态找符号地址
    const findSym = (re) => {
        const e = m.enumerateExports().find(s => re.test(s.name));
        return e ? e.address : null;
    };
    const TEntityBaseDwgIn = findSym(/DwgInFields@TEntityBase/);
    const TDbTextDwgIn = findSym(/dwgInFields@TDbText@@/);
    const TDbWallDwgIn = findSym(/dwgInFields@TDbWall@@/);
    send({type:'i', msg:'TEntityBase::DwgInFields = ' + (TEntityBaseDwgIn ? TEntityBaseDwgIn.toString(16) : 'NOT FOUND')});
    send({type:'i', msg:'TDbText::dwgInFields    = ' + (TDbTextDwgIn ? TDbTextDwgIn.toString(16) : 'NOT FOUND')});
    send({type:'i', msg:'TDbWall::dwgInFields    = ' + (TDbWallDwgIn ? TDbWallDwgIn.toString(16) : 'NOT FOUND')});

    // hook readPoint3d(vtable 0x1a8) + readDouble(0x188) + readByte(0x158) + readString(0xc0)
    let hooked = false;
    function hookFiler(filer) {
        if (hooked) return;
        hooked = true;
        try {
            const vtbl = filer.readPointer();
            send({type:'i', msg:'filer vtbl=' + vtbl.toString(16)});
            const rd = vtbl.add(0x1a8).readPointer();
            send({type:'i', msg:'readPoint3d@' + rd.toString(16)});
            Interceptor.attach(rd, {
                onEnter(a) { this.out = a[1]; this.bp = a[0].add(0x1b8).readU64(); },
                onLeave(retval) {
                    try {
                        const x = this.out.readDouble();
                        const y = this.out.add(8).readDouble();
                        const z = this.out.add(16).readDouble();
                        send({type:'point3d', x:x, y:y, z:z, bp:this.bp.toString()});
                    } catch(e) {}
                }
            });
        } catch(e) { send({type:'err', msg:'hookFiler ' + e}); }
    }

    // 用 TEntityBase::DwgInFields 作为入口（覆盖所有天正实体：墙/文字/柱/门窗）
    if (TEntityBaseDwgIn) {
        Interceptor.attach(TEntityBaseDwgIn, {
            onEnter(args) { hookFiler(args[1]); }  // args[1] = filer (rdx)
        });
    }
    if (TDbTextDwgIn) {
        Interceptor.attach(TDbTextDwgIn, {
            onEnter(args) {
                // dump this 对象内存（位置点 +0x150..0x170 附近 double），dwgIn 前可能未填充
                this.t = args[0];
            },
            onLeave(retval) {
                try {
                    const t = this.t;
                    const offs = [0x148,0x150,0x158,0x160,0x168,0x170];
                    const vals = offs.map(o => {
                        const v = t.add(o).readDouble();
                        return '0x' + o.toString(16) + '=' + (Number.isFinite(v) ? v.toFixed(2) : '?');
                    });
                    send({type:'tdbtext', thisp: t.toString(), vals: vals.join(' ')});
                } catch(e) {}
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
            p = msg['payload']
            t = p.get('type')
            if t == 'i':
                log("INFO  " + p['msg'])
            elif t == 'point3d':
                log("POINT3D x=%.2f y=%.2f z=%.2f  bitpos=%s" % (p['x'], p['y'], p['z'], p['bp']))
            elif t == 'tdbtext':
                log("TDBTEXT %s  %s" % (p['thisp'], p['vals']))
            elif t == 'err':
                log("ERROR " + p['msg'])
            elif t == 'fatal':
                log("FATAL " + p['msg'])
            elif t == 'ready':
                log("就绪。请在天正里重开大通湖建筑物.dwg，等待 120 秒...")
        elif msg.get('type') == 'error':
            log("JS错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    time.sleep(120)
    try: session.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == '__main__':
    main()
