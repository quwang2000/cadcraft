import frida, time
def main():
    s = frida.attach(4696)
    JS = r"""
    const kernal = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
    const base = kernal.base;
    function dump(addr, n, label){
      const b = addr.readByteArray(n);
      const u = new Uint8Array(b);
      let hex=''; for(let i=0;i<u.length;i++){ hex += ('0'+u[i].toString(16)).slice(-2)+' '; }
      send({type:'d', label, addr:addr.toString(16), hex});
    }
    dump(base.add(0x39c850), 16, 'TDbText::ExplodeOrDraw2d');
    dump(base.add(0x39b530), 16, 'TDbMText::ExplodeOrDraw2d');
    dump(base.add(0x3a7520), 16, 'TDbText::dwgInFields');
    dump(base.add(0x7d540), 16, 'GetCenter');
    // 也读 vtable 看 ExplodeOrDraw2d 是否在 vtable
    send({type:'r'});
    """
    sc = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type')=='send':
            p=msg['payload']
            if p.get('type')=='d': print(f"[{p['label']}] @0x{p['addr']}: {p['hex']}")
            elif p.get('type')=='r': print('--- ready ---')
        elif msg.get('type')=='error': print('ERR', msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    time.sleep(2)
    s.detach()
main()
