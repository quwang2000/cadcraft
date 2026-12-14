import frida, io
OUT = r"E:\my soft\CADCraft\investigation\frida_vtbl80_out.txt"
buf = io.StringIO()
def log(*a): print(*a); buf.write(" ".join(str(x) for x in a)+"\n")
def flush():
    with open(OUT,"w",encoding="utf-8") as f: f.write(buf.getvalue())
JS = r"""
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = kernal.base;
send({type:'i', msg:'base='+base.toString(16)});
// TEntityBase vtable = base + 0x705de8（TDbSymbArrow 的 TEntityBase 子对象 vtable）
const vt = base.add(0x705de8);
for (const off of [0x80, 0x88, 0x90, 0x98, 0xa0, 0xb8, 0xc0]) {
    const fn = vt.add(off).readPointer();
    send({type:'v', off:'0x'+off.toString(16), fn:fn.sub(base).toString(16)});
}
"""
def main():
    s = frida.attach(23580); log("attached")
    script = s.create_script(JS)
    def onm(msg,data):
        if msg.get('type')=='send':
            p=msg['payload']
            if p['type']=='i': log("INFO",p['msg'])
            elif p['type']=='v': log(f"  vtable[{p['off']}] = 0x{p['fn']}")
        elif msg.get('type')=='error': log("ERR",msg.get('description'))
    script.on('message', onm); script.load()
    import time; time.sleep(2)
    try: s.detach()
    except: pass
    flush()
main()
