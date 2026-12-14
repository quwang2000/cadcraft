import frida, io, time
OUT = r"E:\my soft\CADCraft\investigation\frida_composing_out.txt"
buf = io.StringIO()
def log(*a): print(*a); buf.write(" ".join(str(x) for x in a)+"\n")
def flush():
    with open(OUT,"w",encoding="utf-8") as f: f.write(buf.getvalue())
JS = r"""
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base='+base.toString(16)});
// hook TDbSymbComposing::dwgInFields（加载时），dump this 字段找插入基点绝对坐标
let n = 0;
Interceptor.attach(base.add(0x37fdb0), {
    onEnter(args) { this._t = args[0]; },
    onLeave(retval) {
        if (n >= 3) return;
        const t = this._t;
        // dump this 前 0x400 字节的所有 double，找几十万 mm 的绝对坐标
        const hits = [];
        for (let off = 0; off < 0x400; off += 8) {
            const v = t.add(off).readDouble();
            if (v > 1000.0 && v < 1e7) hits.push('+0x'+off.toString(16)+'='+v.toFixed(0));
        }
        send({type:'p', thisp:t.toString(16), fields:hits.join(' ')});
        n++;
    }
});
send({type:'r'});
"""
def main():
    s = frida.attach(23580); log("attached")
    script = s.create_script(JS)
    def onm(msg,data):
        if msg.get('type')=='send':
            p=msg['payload']
            if p['type']=='i': log("INFO",p['msg'])
            elif p['type']=='p': log(f">>> this=0x{p['thisp']} 大数字段: {p['fields']}")
            elif p['type']=='r': log("--- ready, 60s: 天正重开图纸触发 dwgInFields ---")
        elif msg.get('type')=='error': log("ERR",msg.get('description'))
    script.on('message', onm); script.load()
    log("loaded, 60s window（需重开图纸）...")
    for i in range(12): time.sleep(5)
    try: s.detach()
    except: pass
    flush()
main()
