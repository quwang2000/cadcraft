import frida, io

OUT = r"E:\my soft\CADCraft\investigation\frida_decrypt_out.txt"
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

// 解密函数指针地址（来自 0xa9d4a0 的 call [rip+0x1fc0b6]）
const ptrAddr = ptr(0xc99518);
const fnPtr = ptrAddr.readPointer();
send({type:'fn', addr: fnPtr.toString(16)});

// 解析 rip 相对调用目标，dump 解密函数汇编
let p = fnPtr;
for (let i = 0; i < 80; i++) {
    try {
        const insn = Instruction.parse(p);
        send({type:'insn', text: insn.address.sub(fnPtr) + '  ' + insn.mnemonic + ' ' + insn.opStr});
        p = insn.next;
    } catch (e) { send({type:'insn', text:'  <err>'}); p = p.add(1); }
}

// 也 dump 0xa9d4a0 里其他 rip 间接调用的目标（0x1fc083/0x1fc0cf 等）
const indirs = [0xc994a3, 0xc994cf, 0xc994d6, 0xc99476]; // 略，先聚焦解密函数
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
            if t == 'fn': log(f"=== 解密函数 @ 0x{p['addr']} ===")
            elif t == 'insn': log("  " + p['text'])
            elif t == 'done': log("=== done ===")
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
