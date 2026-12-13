import frida, io, time

OUT = r"E:\my soft\CADCraft\investigation\frida_readstring_out.txt"
buf = io.StringIO()

def log(*a):
    s = " ".join(str(x) for x in a)
    print(s); buf.write(s + "\n")

def flush():
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(buf.getvalue())

JS = r"""
'use strict';
const kernal = Process.enumerateModules().find(m => m.name.toLowerCase() === 'tch_kernal.arx');
const base = kernal.base;

// hook dwgInFields，读 filer vtable 各槽位（readString 0xc0 / readByte 0x158 / readDouble 0x188）
Interceptor.attach(base.add(0x2b5740), {
    onEnter(args) {
        const filer = args[1];
        const vtbl = filer.readPointer();
        const slots = [0xc0, 0x148, 0x158, 0x180, 0x188, 0x1a8, 0x1d8];
        for (const s of slots) {
            const fn = vtbl.add(s).readPointer();
            send({type:'slot', off:s, addr:fn.toString(16)});
        }
        // 读 readString(0xc0) 的汇编
        const readString = vtbl.add(0xc0).readPointer();
        send({type:'disasm', name:'filer readString(0xc0)', addr:readString.toString(16)});
        let p = readString;
        for (let i = 0; i < 60; i++) {
            try {
                const insn = Instruction.parse(p);
                send({type:'insn', text: insn.address.sub(readString) + '  ' + insn.mnemonic + ' ' + insn.opStr});
                p = insn.next;
            } catch (e) { send({type:'insn', text:'  <err>'}); p = p.add(1); }
        }
        this.done = true;
    }
});
send({type:'ready'});
"""

def main():
    pid = 31104
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, e); flush(); return
    script = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type') == 'send':
            p = msg['payload']; t = p.get('type')
            if t == 'slot': log(f"  filer vtable[0x{p['off']:x}] = 0x{p['addr']}")
            elif t == 'disasm': log(f"\n=== {p['name']} @ 0x{p['addr']} ===")
            elif t == 'insn': log("  " + p['text'])
            elif t == 'ready': log("--- ready, 60s: 天正 ZOOM E 触发 dwgInFields? 或直接等 ---")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))
    script.on('message', on_message)
    script.load()
    log("loaded, 30s...")
    for i in range(6):
        time.sleep(5)
    try: s.detach()
    except Exception: pass
    log("=== done ===")
    flush()

if __name__ == "__main__":
    main()
