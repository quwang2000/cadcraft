# -*- coding: utf-8 -*-
"""诊断：确认加载的 tch_kernal.arx 版本 + 候选 RVA 处是否像函数入口。"""
import sys, io

try:
    import frida
except ImportError:
    print("Frida not installed"); sys.exit(1)

buf = io.StringIO()
def log(*a):
    s = " ".join(str(x) for x in a); print(s); buf.write(s + "\n")

JS = r'''
'use strict';
var m = Process.enumerateModules().find(function (x) {
    return x.name.toLowerCase() === 'tch_kernal.arx';
});
if (!m) { send({type:'fatal', msg:'tch_kernal.arx not loaded'}); }
else {
    var base = m.base;
    send({type:'i', msg:'path=' + m.path});
    send({type:'i', msg:'base=' + base.toString(16) + ' size=' + m.size});
    // 候选 RVA：sys24=0x348030, sys25 偏移±0x2230，及 frida_dump_all 注释里的 0x344650
    var cands = [0x348030, 0x344650, 0x348030 + 0x2230, 0x348030 - 0x2230, 0x34f910, 0x34f910 + 0x2230];
    for (var i = 0; i < cands.length; i++) {
        var rva = cands[i];
        try {
            var p = base.add(rva);
            var b = p.readByteArray(16);
            var hex = '';
            var bytes = new Uint8Array(b);
            for (var j = 0; j < bytes.length; j++) hex += ('0' + bytes[j].toString(16)).slice(-2) + ' ';
            send({type:'c', rva:'0x'+rva.toString(16), hex:hex});
        } catch (e) {
            send({type:'c', rva:'0x'+rva.toString(16), hex:'READ FAIL: '+e});
        }
    }
}
'''

def main():
    target = sys.argv[1] if len(sys.argv) > 1 else "acad.exe"
    session = None
    try: session = frida.attach(int(target))
    except Exception: pass
    if session is None:
        try: session = frida.attach(target)
        except Exception as e:
            log("ATTACH FAILED:", type(e).__name__, e); return
    log("attached", session.pid)
    def onm(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']
            if p['type'] == 'i': log("INFO", p['msg'])
            elif p['type'] == 'fatal': log("FATAL", p['msg'])
            elif p['type'] == 'c': log("  rva %s : %s" % (p['rva'], p['hex']))
        elif msg.get('type') == 'error': log("ERR", msg.get('description'))
    script = session.create_script(JS)
    script.on('message', onm); script.load()
    import time; time.sleep(3)
    try: session.detach()
    except Exception: pass
    print("\n=== diag output ===")
    print(buf.getvalue())

main()
