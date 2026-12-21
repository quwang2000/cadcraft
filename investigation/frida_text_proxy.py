# -*- coding: utf-8 -*-
"""V8 文字 proxy 结构定死：hook TDbText::dwgInFields 链，在 common data 结束
(AcDbEntity::dwgInFields onLeave) 到 TEntityBase::DwgInFields onEnter 之间的 proxy 区间，
记录每次 filer 方法调用(方法名+返回值) 和位游标(+0x40 字节索引 / +0x1b8 bitpos)。
目标：定死文字 proxy 字段序列(class_id/sub/ver×2/from_dxf)，找出和墙的差异。

用法（管理员终端，AutoCAD 2022/2025 + 天正已开大通湖）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_text_proxy.py"
重开大通湖触发，看到 proxy_call 行可 Ctrl+C 停。输出 -> frida_text_proxy_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_text_proxy_out.txt"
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
if (!acdb || !kern) { send({type:'fatal', msg:'acdb/tch_kernal 未加载，先在天正开一张图'}); }
else {
    const findSym = (re, m) => { const e = m.enumerateExports().find(s => re.test(s.name)); return e ? e.address : null; };
    const acdbEntity = acdb.findExportByName('?dwgInFields@AcDbEntity@@UEAA?AW4ErrorStatus@Acad@@PEAVAcDbDwgFiler@@@Z');
    const TEntityBaseDwgIn = findSym(/DwgInFields@TEntityBase/, kern);
    const TDbTextDwgIn = findSym(/dwgInFields@TDbText@@/, kern);
    const TDbWallDwgIn = findSym(/dwgInFields@TDbWall@@/, kern);

    send({type:'i', msg:'acdb=' + acdb.name});
    send({type:'i', msg:'AcDbEntity::dwgInFields = ' + (acdbEntity ? acdbEntity.toString(16) : 'NF')});
    send({type:'i', msg:'TEntityBase::DwgInFields = ' + (TEntityBaseDwgIn ? TEntityBaseDwgIn.toString(16) : 'NF')});
    send({type:'i', msg:'TDbText::dwgInFields    = ' + (TDbTextDwgIn ? TDbTextDwgIn.toString(16) : 'NF')});
    send({type:'i', msg:'TDbWall::dwgInFields    = ' + (TDbWallDwgIn ? TDbWallDwgIn.toString(16) : 'NF')});

    let inText = false;
    let inWall = false;
    let curKind = '';
    let inProxy = false;
    let inTEB = false;
    let filerHooked = false;

    const BI = (f) => { try { return f.add(0x40).readU32(); } catch(e){ return -1; } };
    const BP = (f) => { try { return f.add(0x1b8).readU64().toString(); } catch(e){ return '?'; } };

    function hookFiler(filer) {
        if (filerHooked) return;
        filerHooked = true;
        try {
            const vtbl = filer.readPointer();
            send({type:'i', msg:'filer vtbl=' + vtbl.toString(16)});
            const methods = [
                ['readString', 0xc0, 'str'],
                ['readInt32', 0x108, 'i32'],
                ['readInt16', 0x118, 'i16'],
                ['readUInt16', 0x148, 'u16'],
                ['readUInt8', 0x158, 'u8'],
                ['readBoolean', 0x168, 'bool'],
                ['readBool', 0x178, 'bool'],
                ['readDouble', 0x188, 'double'],
                ['readAcDbHandle', 0xe8, 'handle'],
            ];
            for (const [name, off, kind] of methods) {
                try {
                    const p = vtbl.add(off).readPointer();
                    if (p.isNull()) continue;
                    Interceptor.attach(p, {
                        onEnter(a) { this.out = a[1]; this.f = a[0]; },
                        onLeave(retval) {
                            if (!inProxy && !inTEB) return;
                            let v = '?';
                            try {
                                if (kind === 'str') {
                                    const pp = this.out.readPointer();
                                    v = pp.isNull() ? 'null' : '"' + pp.readUtf16String(200) + '"';
                                } else if (kind === 'i32') v = retval.toInt32();
                                else if (kind === 'i16') v = retval.toInt32();
                                else if (kind === 'u16') v = this.out ? this.out.readU16() : retval.toInt32();
                                else if (kind === 'u8') v = this.out ? this.out.readU8() : retval.toInt32();
                                else if (kind === 'bool') v = retval.toInt32() ? 1 : 0;
                                else if (kind === 'double') v = this.out ? this.out.readDouble() : '?';
                                else if (kind === 'handle') v = this.out ? '0x' + this.out.readU64().toString(16) : '?';
                            } catch(e) {}
                            send({type:'proxy_call', kind:curKind, name:name, v:v, bi:BI(this.f), bp:BP(this.f), zone: inTEB ? 'TEB' : 'proxy'});
                        }
                    });
                } catch(e) {}
            }
            send({type:'i', msg:'filer methods hooked'});
        } catch(e) { send({type:'err', msg:'hookFiler ' + e}); }
    }

    if (TDbTextDwgIn) {
        Interceptor.attach(TDbTextDwgIn, {
            onEnter(a) { inText = true; curKind = 'TEXT'; hookFiler(a[1]); },
            onLeave() { inText = false; inProxy = false; }
        });
    }
    if (TDbWallDwgIn) {
        Interceptor.attach(TDbWallDwgIn, {
            onEnter(a) { inWall = true; curKind = 'WALL'; hookFiler(a[1]); },
            onLeave() { inWall = false; inProxy = false; }
        });
    }

    if (acdbEntity) {
        Interceptor.attach(acdbEntity, {
            onEnter(a) { this.f = a[1]; this.bi0 = BI(a[1]); this.bp0 = BP(a[1]); },
            onLeave() {
                if (!inText && !inWall) return;
                const bi1 = BI(this.f), bp1 = BP(this.f);
                send({type:'common_end', kind:curKind, bi0:this.bi0, bi1:bi1, dbi:bi1-this.bi0, bp0:this.bp0, bp1:bp1});
                inProxy = true;
            }
        });
    }

    if (TEntityBaseDwgIn) {
        Interceptor.attach(TEntityBaseDwgIn, {
            onEnter(a) {
                if (!inText && !inWall) return;
                const f = a[1];
                const bi = BI(f);
                let byte_bi = '?', byte_bi1 = '?', byte48_bi = '?', hex48 = '?';
                try {
                    const dp = f.add(0x38).readPointer();
                    byte_bi = dp.add(bi).readU8();
                    byte_bi1 = dp.add(bi + 1).readU8();
                } catch(e) {}
                try {
                    const dp48 = f.add(0x48).readPointer();
                    byte48_bi = dp48.add(bi).readU8();
                    hex48 = Array.from({length:48}, (_,i) => ('0'+dp48.add(i).readU8().toString(16)).slice(-2)).join(' ');
                } catch(e) {}
                const bitoff = (() => { try { return f.add(0x10).readU32(); } catch(e){ return -1; } })();
                send({type:'teb_start', kind:curKind, bi:bi, bp:BP(f), bitoff:bitoff, byte_bi:byte_bi, byte_bi1:byte_bi1, byte48_bi:byte48_bi, hex48:hex48});
                inProxy = false;
                inTEB = true;
            },
            onLeave() {
                if (!inText && !inWall) return;
                inTEB = false;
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
            elif t == 'common_end': log("[%s] COMMON_END bi %s->%s (d=%s)  bitpos %s->%s" % (p.get('kind','?'), p['bi0'], p['bi1'], p['dbi'], p['bp0'], p['bp1']))
            elif t == 'teb_start': log("[%s] TEB_START  bi=%s bitpos=%s bitoff=%s  byte[bi]=%s byte[bi+1]=%s  byte48[bi]=%s\n     hex48=%s" % (p.get('kind','?'), p['bi'], p['bp'], p['bitoff'], p['byte_bi'], p['byte_bi1'], p['byte48_bi'], p['hex48']))
            elif t == 'proxy_call': log("[%s][%s] %-14s = %-22s  bi=%s bp=%s" % (p.get('kind','?'), p.get('zone','?'), p['name'], p['v'], p['bi'], p['bp']))
            elif t == 'err': log("ERROR " + p['msg'])
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开大通湖触发，看到 proxy_call 行可 Ctrl+C 停。")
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
