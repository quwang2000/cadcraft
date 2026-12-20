# -*- coding: utf-8 -*-
"""Hook AcDbMemoryDwgFiler 的 readString + readDouble(0x188) + readByte(0x158) + readInt16(0x148)，
dump 每个字段读取的 bit 位置 + 返回值，定死 TEntityBase::DwgInFields 字段序列。

用法（管理员终端，AutoCAD+天正已开大通湖）：
  python frida_readstring.py
加载后在天正里重开大通湖触发读取，120 秒后自动 dump。
"""
import frida
import io

OUT = r"E:\my soft\CADCraft\investigation\frida_readstring_out.txt"
buf = io.StringIO()

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s)
    buf.write(s + "\n")

def flush():
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(buf.getvalue())

JS = r"""
'use strict';
const acdb = Process.enumerateModules().find(m => m.name.toLowerCase() === 'acdb24.dll');
if (!acdb) { send({err:'acdb24.dll not loaded'}); }
const base = acdb.base;
const readString = base.add(0x37290);

let n = 0;
let hooked = false;

function bitposOf(t) { return t.add(0x1b8).readU64(); }

function hookFil(t, addr, name, kind) {
    Interceptor.attach(addr, {
        onEnter(a) {
            this.t = a[0];
            this.out = a[1];
            this.bp = bitposOf(this.t);
            this.bi = this.t.add(0x40).readU32();
        },
        onLeave(retval) {
            const bp2 = bitposOf(this.t);
            const bi2 = this.t.add(0x40).readU32();
            let v = '?';
            try {
                if (kind === 'double') v = this.out.readDouble();
                else if (kind === 'point3d') {
                    v = this.out.readDouble() + ',' + this.out.add(8).readDouble() + ',' + this.out.add(16).readDouble();
                }
                else v = retval.toInt32();
            } catch (e) {}
            send({fn: name, v: v, bi_in: this.bi, bi_out: bi2, bp_in: this.bp.toString(), bp_out: bp2.toString(), consumed: bp2.sub(this.bp).toString()});
        }
    });
}

// hook TEntityBase::DwgInFields（tch_kernal 0x49c420），入口就 hook filer 的 read*（含 version byte）
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase() === 'tch_kernal.arx');
if (kernal) {
    Interceptor.attach(kernal.base.add(0x49c420), {
        onEnter(args) {
            const filer = args[1];  // rdx = filer
            if (!hooked) {
                const vtbl = filer.readPointer();
                hookFil(filer, vtbl.add(0x188).readPointer(), 'readDouble', 'double');
                hookFil(filer, vtbl.add(0x158).readPointer(), 'readByte', 'byte');
                hookFil(filer, vtbl.add(0x148).readPointer(), 'readInt16', 'int16');
                hookFil(filer, vtbl.add(0x1a8).readPointer(), 'readPoint3d', 'point3d');
                hooked = true;
                send({ready2: true, vtbl: vtbl.toString(), kernal: kernal.base.toString()});
            }
        }
    });
}

Interceptor.attach(readString, {
    onEnter(args) {
        this.t = args[0];
        this.out = args[1];
        this.bp = bitposOf(this.t);
        this.bi = this.t.add(0x40).readU32();
    },
    onLeave(retval) {
        let s = "";
        try {
            const p = this.out.readPointer();
            if (!p.isNull()) s = p.readUtf16String(64);
        } catch (e) { s = '<err>'; }
        const bp2 = bitposOf(this.t);
        const bi2 = this.t.add(0x40).readU32();
        send({fn: 'readString', s: s, bi_in: this.bi, bi_out: bi2, bp_in: this.bp.toString(), bp_out: bp2.toString(), consumed: bp2.sub(this.bp).toString()});
    }
});
send({ready:true, readString: readString.toString()});
"""

def main():
    device = frida.get_local_device()
    session = None
    try:
        session = device.attach("acad.exe")
    except frida.ProcessNotFoundError:
        for proc in device.enumerate_processes():
            if "acad" in proc.name.lower():
                session = device.attach(proc.pid)
                break
    if session is None:
        log("找不到 acad.exe"); flush(); return
    log("attached pid", session.pid)

    script = session.create_script(JS)
    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']
            if p.get('ready'):
                log("hook 就绪 readString@%s" % p['readString'])
            elif p.get('ready2'):
                log("filer vtable@%s，readDouble/readByte/readInt16 已 hook" % p['vtbl'])
            elif p.get('err'):
                log("错误:", p['err'])
            else:
                if 's' in p:
                    log("[%3d] readString '%s'  byteidx %d->%d  bitpos %s->%s  消耗 %s bit"
                        % (n, p['s'], p['bi_in'], p['bi_out'], p['bp_in'], p['bp_out'], p['consumed']))
                else:
                    log("      %s = %s  byteidx %d->%d  bitpos %s->%s  消耗 %s bit"
                        % (p['fn'], p['v'], p['bi_in'], p['bi_out'], p['bp_in'], p['bp_out'], p['consumed']))
        elif msg.get('type') == 'error':
            log("JS 错误:", msg.get('description'))
    script.on('message', on_message)
    script.load()
    log("loaded。请在天正里重开大通湖触发读取。等待 120 秒...")
    import time
    time.sleep(120)
    try:
        session.detach()
    except Exception:
        pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
