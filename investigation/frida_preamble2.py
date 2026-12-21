# -*- coding: utf-8 -*-
"""精确读前导攻坚：hook acdb25.dll 的 AcDbEntity::dwgInFields(common data) + 天正的
TEntityBase::DwgInFields，dump 两者的 filer 位位置(重组流)。定死 common data 结束位、
TEntityBase 起始位、中间 proxy fields 占多少 bit，以及各实体的 visual 字段差异。

用法（管理员终端，AutoCAD+天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_preamble2.py"
重开大通湖触发，看到行可 Ctrl+C 停。输出 -> frida_preamble2_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_preamble2_out.txt"
_f = open(OUT, "w", encoding="utf-8")

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s, flush=True)
    _f.write(s + "\n")
    _f.flush()

JS = r"""
'use strict';
// acdb25.dll 的 AcDbEntity::dwgInFields
const acdb = Process.enumerateModules().find(x => x.name.toLowerCase() === 'acdb25.dll')
    || Process.enumerateModules().find(x => x.name.toLowerCase() === 'acdb24.dll');
const kern = Process.enumerateModules().find(x => x.name.toLowerCase() === 'tch_kernal.arx');
if (!acdb || !kern) { send({type:'fatal', msg:'acdb/tch_kernal 未加载'}); }
else {
    const acdbBase = acdb.base;
    const kernBase = kern.base;
    send({type:'i', msg:'acdb=' + acdb.name + ' base=' + acdbBase.toString(16)});
    send({type:'i', msg:'kern base=' + kernBase.toString(16)});

    // acdb25 的 AcDbEntity::dwgInFields（导出符号）
    const acdbEntity = acdb.findExportByName('?dwgInFields@AcDbEntity@@UEAA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z');
    send({type:'i', msg:'AcDbEntity::dwgInFields = ' + (acdbEntity ? acdbEntity.toString(16) : 'NOT FOUND')});

    // 天正 TEntityBase::DwgInFields（符号枚举）
    const teb = kern.enumerateExports().find(s => s.name.includes('DwgInFields@TEntityBase'));
    const tebAddr = teb ? teb.address : null;
    send({type:'i', msg:'TEntityBase::DwgInFields = ' + (tebAddr ? tebAddr.toString(16) : 'NOT FOUND')});

    function bp(filer) { try { return filer.add(0x1b8).readU64().toString(); } catch(e){ return '?'; } }

    // hook AcDbEntity::dwgInFields：onLeave dump common data 结束位
    if (acdbEntity) {
        Interceptor.attach(acdbEntity, {
            onEnter(a){ this.filer = a[1]; this.bp0 = bp(a[1]); },
            onLeave(ret){ send({type:'entity', bp_in: this.bp0, bp_out: bp(this.filer)}); }
        });
    }
    // hook TEntityBase::DwgInFields：onEnter dump 起始位
    if (tebAddr) {
        Interceptor.attach(tebAddr, {
            onEnter(a){ send({type:'teb', bp: bp(a[1])}); }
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
            elif t == 'entity': log("ENTITY common data %s -> %s (消耗 %s)" % (p['bp_in'], p['bp_out'], (int(p['bp_out'])-int(p['bp_in'])) if p['bp_out'] != '?' and p['bp_in'] != '?' else '?'))
            elif t == 'teb': log("  TEB   起始位 %s" % p['bp'])
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到 ENTITY/TEB 行可 Ctrl+C 停。")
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
