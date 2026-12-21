# -*- coding: utf-8 -*-
"""V8 楼面（散水/台阶/坡道/板）顶点 Frida 实测：hook readPoint2d(0x198)/readInt16(0x148)/
readDouble(0x188)，dump 每个楼面实体的顶点数和顶点坐标。

用法（管理员终端，AutoCAD 2022/2025 + 天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_v8_floor.py"
然后在天正里重开大通湖建筑物.dwg 触发读取，120 秒自动 dump。
输出 -> frida_v8_floor_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_v8_floor_out.txt"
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
    const findSym = (re) => { const e = m.enumerateExports().find(s => re.test(s.name)); return e ? e.address : null; };
    const slab = findSym(/dwgInFields@TDbSlab@@/);
    const apron = findSym(/dwgInFields@TDbApron@@/);
    const step = findSym(/dwgInFields@TDbStep@@/);
    const ascent = findSym(/dwgInFields@TDbAscent@@/);
    send({type:'i', msg:'TDbSlab=' + (slab ? slab.toString(16) : '?') + ' TDbApron=' + (apron ? apron.toString(16) : '?') + ' TDbStep=' + (step ? step.toString(16) : '?') + ' TDbAscent=' + (ascent ? ascent.toString(16) : '?')});

    let hooked = false;
    function hookFiler(filer) {
        if (hooked) return;
        hooked = true;
        try {
            const vtbl = filer.readPointer();
            const rp2 = vtbl.add(0x198).readPointer();  // readPoint2d
            const ri16 = vtbl.add(0x148).readPointer(); // readInt16
            const rd = vtbl.add(0x188).readPointer();   // readDouble
            send({type:'i', msg:'vtbl=' + vtbl.toString(16) + ' readPoint2d@' + rp2.toString(16) + ' readInt16@' + ri16.toString(16)});
            Interceptor.attach(ri16, {
                onEnter(a){ this.t=a[0]; this.out=a[1]; this.bp=a[0].add(0x1b8).readU64(); },
                onLeave(ret){ try { const v=this.out.readU16(); send({type:'int16', v:v, bp:this.bp.toString()}); } catch(e){} }
            });
            Interceptor.attach(rp2, {
                onEnter(a){ this.t=a[0]; this.out=a[1]; this.bp=a[0].add(0x1b8).readU64(); },
                onLeave(ret){ try { const x=this.out.readDouble(); const y=this.out.add(8).readDouble(); send({type:'point2d', x:x, y:y, bp:this.bp.toString()}); } catch(e){} }
            });
            Interceptor.attach(rd, {
                onEnter(a){ this.t=a[0]; this.out=a[1]; this.bp=a[0].add(0x1b8).readU64(); },
                onLeave(ret){ try { const v=this.out.readDouble(); send({type:'double', v:v, bp:this.bp.toString()}); } catch(e){} }
            });
        } catch(e){ send({type:'err', msg:'hookFiler '+e}); }
    }
    // 用 TEntityBase::DwgInFields 入口覆盖所有实体（含楼面）
    const teb = findSym(/DwgInFields@TEntityBase/);
    if (teb) Interceptor.attach(teb, { onEnter(args){ hookFiler(args[1]); } });
    // 楼面类入口（onLeave dump 对象内存里可能的顶点）
    [['TDbApron', apron], ['TDbStep', step], ['TDbAscent', ascent], ['TDbSlab', slab]].forEach(([n, addr]) => {
        if (!addr) return;
        Interceptor.attach(addr, {
            onEnter(args){ this.t = args[0]; this.n = n; },
            onLeave(ret){
                try {
                    // 楼面对象内存里找几十米坐标（顶点可能是 PointList）
                    const big = [];
                    for (let off = 0x140; off <= 0x1c0; off += 8) {
                        const v = this.t.add(off).readDouble();
                        if (Number.isFinite(v) && Math.abs(v) > 50 && Math.abs(v) < 1e7) {
                            big.push('0x' + off.toString(16) + '=' + v.toFixed(2));
                        }
                    }
                    send({type:'floor', cls:this.n, thisp:this.t.toString(), big:big});
                } catch(e){}
            }
        });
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
            elif t == 'int16': log("INT16  v=%s bitpos=%s" % (p['v'], p['bp']))
            elif t == 'point2d': log("POINT2D x=%.2f y=%.2f bitpos=%s" % (p['x'], p['y'], p['bp']))
            elif t == 'double': log("DOUBLE v=%.2f bitpos=%s" % (p['v'], p['bp']))
            elif t == 'floor': log("FLOOR %s %s  %s" % (p['cls'], p['thisp'], p['big'].join(' ')))
            elif t == 'err': log("ERROR " + p['msg'])
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。请在天正里重开大通湖，等待 120 秒...")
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
