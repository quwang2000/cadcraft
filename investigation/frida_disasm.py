import frida, io

OUT = r"E:\my soft\CADCraft\investigation\frida_disasm_out.txt"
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

function disasm(name, rva, n) {
    const addr = base.add(rva);
    send({type:'hdr', name:name, addr:'0x'+addr.toString(16)});
    let p = addr;
    for (let i = 0; i < n; i++) {
        try {
            const insn = Instruction.parse(p);
            send({type:'insn', text: insn.address.sub(addr) + '  ' + insn.mnemonic + ' ' + insn.opStr});
            p = insn.next;
        } catch (e) {
            send({type:'insn', text:'  <err> ' + e.message});
            p = p.add(1);
        }
    }
}

disasm('GetBaseLen@TDbSymbElevation', 0x35b0b0, 40);
disasm('GetAlignment@TDbText', 0x39e800, 40);
disasm('ExplodeOrDraw2d@TDbSymbElevation', 0x34f910, 30);
send({type:'done'});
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
            if t == 'hdr': log(f"\n=== {p['name']} @ 0x{p['addr']} ===")
            elif t == 'insn': log("  " + p['text'])
            elif t == 'done': log("\n=== done ===")
        elif msg.get('type') == 'error':
            log("SCRIPT ERROR:", msg.get('description'), msg.get('stack'))
    script.on('message', on_message)
    script.load()
    import time; time.sleep(2)
    try: s.detach()
    except Exception: pass
    flush()

if __name__ == "__main__":
    main()
