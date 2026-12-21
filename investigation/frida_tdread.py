# -*- coding: utf-8 -*-
"""通用天正字段 dump：hook 全部 TDRead* 函数（TDReadDouble/TDReadItem 各类型）+ filer
readPoint3d/readPoint2d/readDouble/readInt16/readByte/readString，dump 每个字段的
version/flag/返回值/bitpos。逆任意新实体（坡道/台阶等）时跑一次即可拿到字段序列。

用法（管理员终端，AutoCAD+天正已开目标图）：
    python "E:\\my soft\\CADCraft\\investigation\\frida_tdread.py"
重开目标 dwg 触发读取，看到刷字段行就可 Ctrl+C 停。输出 -> frida_tdread_out.txt
"""
import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed: pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_tdread_out.txt"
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

    // 用符号枚举动态找 TDRead* 函数（TgDataEncrypt 有导出符号）。
    // 用 includes 子串匹配，避免 mangled 名里 @@@ / ? 的正则特殊字符坑。
    const syms = m.enumerateExports();
    const findByName = (kw) => {
        const e = syms.find(s => s.name.includes('TDReadItem@TgDataEncrypt') && s.name.includes(kw));
        return e ? e.address : null;
    };
    const find = (re) => { const e = syms.find(s => re.test(s.name)); return e ? e.address : null; };
    const TDR = {
        'TDReadDouble':        find(/TDReadDouble@TgDataEncrypt/),
        'TDReadItem(byte)':    findByName('PEAE@'),
        'TDReadItem(ushort)':  findByName('PEAG@'),
        'TDReadItem(Point3d)': findByName('AcGePoint3d'),
        'TDReadItem(Point2d)': findByName('AcGePoint2d'),
        'TDReadItem(Vector3d)':findByName('AcGeVector3d'),
        'TDReadItem(SoftPtr)': findByName('AcDbSoftPointerId'),
        'TDReadHardPtr':       find(/TDReadHardPointerId@TgDataEncrypt/),
        'TDReadInt32':         find(/TDReadInt32@TgDataEncrypt/),
        'TDReadBool':          find(/TDReadBool@TgDataEncrypt/),
    };
    for (const [k, v] of Object.entries(TDR)) {
        send({type:'i', msg: k + ' = ' + (v ? v.sub(base).toString(16) : 'NOT FOUND')});
    }

    function bitpos(t) { try { return t.add(0x1b8).readU64().toString(); } catch(e){ return '?'; } }

    // 通用 TDRead* hook：签名 (version=rcx, flag=rdx, filer=r8, out=r9)
    function hookTD(name, addr, kind) {
        if (!addr) return;
        Interceptor.attach(addr, {
            onEnter(a) {
                this.ver = a[0].toInt32();
                this.flag = a[1].toInt32();
                this.out = a[3];
                this.bp = bitpos(a[2]);
            },
            onLeave(ret) {
                let v = '?';
                try {
                    if (kind === 'double') v = this.out.readDouble().toFixed(4);
                    else if (kind === 'byte') v = '0x' + this.out.readU8().toString(16);
                    else if (kind === 'ushort') v = this.out.readU16();
                    else if (kind === 'int32') v = this.out.readS32();
                    else if (kind === 'bool') v = this.out.readU8() ? 'true' : 'false';
                    else if (kind === 'point3d') {
                        v = this.out.readDouble().toFixed(2) + ',' + this.out.add(8).readDouble().toFixed(2) + ',' + this.out.add(16).readDouble().toFixed(2);
                    } else if (kind === 'point2d') {
                        v = this.out.readDouble().toFixed(2) + ',' + this.out.add(8).readDouble().toFixed(2);
                    } else if (kind === 'softptr' || kind === 'hardptr') {
                        v = '0x' + this.out.readU64().toString(16);
                    }
                } catch(e) {}
                send({type:'td', name:name, ver:this.ver, flag:this.flag, v:v, bp:this.bp});
            }
        });
    }
    hookTD('TDReadDouble',        TDR['TDReadDouble'],        'double');
    hookTD('TDReadItem(byte)',    TDR['TDReadItem(byte)'],    'byte');
    hookTD('TDReadItem(ushort)',  TDR['TDReadItem(ushort)'],  'ushort');
    hookTD('TDReadItem(Point3d)', TDR['TDReadItem(Point3d)'], 'point3d');
    hookTD('TDReadItem(Point2d)', TDR['TDReadItem(Point2d)'], 'point2d');
    hookTD('TDReadItem(Vector3d)',TDR['TDReadItem(Vector3d)'],'point3d');
    hookTD('TDReadItem(SoftPtr)', TDR['TDReadItem(SoftPtr)'], 'softptr');
    hookTD('TDReadHardPtr',       TDR['TDReadHardPtr'],       'hardptr');
    hookTD('TDReadInt32',         TDR['TDReadInt32'],         'int32');
    hookTD('TDReadBool',          TDR['TDReadBool'],          'bool');

    // filer 明文 read*（version<16 路径）：通过 TEntityBase::DwgInFields 入口 hook filer vtable
    const teb = find(/DwgInFields@TEntityBase/);
    let hookedFil = false;
    function hookFiler(filer) {
        if (hookedFil) return;
        hookedFil = true;
        try {
            const vtbl = filer.readPointer();
            const rd3 = vtbl.add(0x1a8).readPointer();  // readPoint3d
            const rd2 = vtbl.add(0x198).readPointer();  // readPoint2d
            const rd  = vtbl.add(0x188).readPointer();  // readDouble
            const ri16= vtbl.add(0x148).readPointer();  // readInt16
            const rb  = vtbl.add(0x158).readPointer();  // readByte
            const rs  = vtbl.add(0xc0).readPointer();   // readString
            send({type:'i', msg:'filer vtbl=' + vtbl.toString(16)});
            function hookF(name, addr, kind) {
                Interceptor.attach(addr, {
                    onEnter(a){ this.out = a[1]; this.bp = bitpos(a[0]); },
                    onLeave(ret){
                        let v = '?';
                        try {
                            if (kind === 'double') v = this.out.readDouble().toFixed(4);
                            else if (kind === 'int16') v = this.out.readU16();
                            else if (kind === 'byte') v = '0x' + this.out.readU8().toString(16);
                            else if (kind === 'point3d') v = this.out.readDouble().toFixed(2)+','+this.out.add(8).readDouble().toFixed(2)+','+this.out.add(16).readDouble().toFixed(2);
                            else if (kind === 'point2d') v = this.out.readDouble().toFixed(2)+','+this.out.add(8).readDouble().toFixed(2);
                            else if (kind === 'string') { const p = this.out.readPointer(); v = p.isNull() ? '""' : p.readUtf16String(40); }
                        } catch(e){}
                        send({type:'td', name:name, ver:0, flag:0, v:v, bp:this.bp});
                    }
                });
            }
            hookF('readPoint3d', rd3, 'point3d');
            hookF('readPoint2d', rd2, 'point2d');
            hookF('readDouble',  rd,  'double');
            hookF('readInt16',   ri16,'int16');
            hookF('readByte',    rb,  'byte');
            hookF('readString',  rs,  'string');
        } catch(e){ send({type:'err', msg:'hookFiler '+e}); }
    }
    if (teb) Interceptor.attach(teb, { onEnter(args){ hookFiler(args[1]); } });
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
            elif t == 'td':
                log("%-24s v=%-4s flag=%-4s = %s  bitpos=%s" % (p['name'], p['ver'], p['flag'], p['v'], p['bp']))
            elif t == 'err': log("ERROR " + p['msg'])
            elif t == 'fatal': log("FATAL " + p['msg'])
            elif t == 'ready': log("就绪。重开目标 dwg 触发读取，看到字段行可 Ctrl+C 停。")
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
