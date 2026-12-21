# -*- coding: utf-8 -*-
"""精确逆 common data 的 visual 字段：hook filer 的 readBit/readHandle（visual flag+handle）
+ AcDbEntity::dwgInFields 分界，dump common data 里 visual 字段的 bit 序列。
定死墙 vs 文字的 visual 差异（edge handle 8bit）。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_common.py"
重开大通湖触发，看到行可 Ctrl+C 停。输出 -> frida_common_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_common_out.txt"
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
    send({type:'i', msg:'acdb=' + acdb.name});
    const acdbEntity = acdb.findExportByName('?dwgInFields@AcDbEntity@@UEAA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z');
    const teb = kern.enumerateExports().find(s => s.name.includes('DwgInFields@TEntityBase'));
    const tebAddr = teb ? teb.address : null;

    let inEntity = false;  // 当前是否在 AcDbEntity::dwgInFields 内
    let filerHooked = false;

    // hook AcDbEntity::dwgInFields：标记 common data 区间
    if (acdbEntity) {
        Interceptor.attach(acdbEntity, {
            onEnter(a){ inEntity = true; hookFiler(a[1]); },
            onLeave(r){ inEntity = false; send({type:'bound', what:'entity_end'}); }
        });
    }
    // hook TEntityBase::DwgInFields：标记天正字段区间
    if (tebAddr) {
        Interceptor.attach(tebAddr, {
            onEnter(a){ send({type:'bound', what:'teb_start'}); }
        });
    }

    function hookFiler(filer) {
        if (filerHooked) return;
        filerHooked = true;
        const vtbl = filer.readPointer();
        // 枚举 vtable 前 0x40 个槽位，找 readBit/readHandle 等
        const slots = [];
        for (let off = 0; off < 0x100; off += 8) {
            try {
                const p = vtbl.add(off).readPointer();
                if (!p.isNull()) slots.push({off: off, addr: p});
            } catch(e){}
        }
        // hook 常见槽位：readBit(0x50?)、readHandle(0x98)、read2bits、readByte(0x158)、readInt16(0x148)
        function h(name, off, kind) {
            const p = vtbl.add(off).readPointer();
            if (p.isNull()) return;
            Interceptor.attach(p, {
                onEnter(a){ this.out = a[1]; this.bi = a[0].add(0x40).readU32(); },
                onLeave(ret){
                    let v = '?';
                    try {
                        if (kind === 'bit') v = ret.toInt32();
                        else if (kind === 'handle') v = '0x' + this.out.readU64().toString(16);
                        else if (kind === 'byte') v = '0x' + this.out.readU8().toString(16);
                        else if (kind === 'int16') v = this.out.readU16();
                        else if (kind === '2bits') v = ret.toInt32();
                    } catch(e){}
                    send({type:'f', name:name, v:v, bi:this.bi, inEntity: inEntity});
                }
            });
        }
        h('readByte', 0x158, 'byte');
        h('readInt16', 0x148, 'int16');
        h('readHandle', 0x98, 'handle');
        // readBit/read2bits/readBitShort/readBitLong 的槽位用枚举找（dump 出来再确认）
        for (const s of slots) {
            if (s.off <= 0x90) {
                h('slot' + s.off.toString(16), s.off, 'bit');
            }
        }
        send({type:'i', msg:'filer vtbl=' + vtbl.toString(16) + ' 已 hook'});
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
            elif t == 'bound': log("=== %s ===" % p['what'])
            elif t == 'f': log("[%s] %s=%s bi=%s" % ('E' if p['inEntity'] else 'T', p['name'], p['v'], p['bi']))
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到行可 Ctrl+C 停。")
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
