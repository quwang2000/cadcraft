import frida, io
OUT = r"E:\my soft\CADCraft\investigation\frida_probe_out.txt"
buf = io.StringIO()
def log(*a):
    s = " ".join(str(x) for x in a); print(s); buf.write(s+"\n")
def flush():
    with open(OUT,"w",encoding="utf-8") as f: f.write(buf.getvalue())
JS = r"""
'use strict';
send({type:'i', msg:'modules matching tch_kernal:'});
Process.enumerateModules().forEach(m => {
  if (/tch_kernal/i.test(m.name)) {
    send({type:'m', name:m.name, base:m.base.toString(16), size:m.size.toString(16), path:m.path});
  }
});
send({type:'r'});
"""
def main():
    pid = 4696
    try:
        s = frida.attach(pid); log("attached", s.pid)
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, str(e)); flush(); return
    sc = s.create_script(JS)
    def on_message(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO", p['msg'])
            elif t=='m': log("MOD", p['name'], "base=0x"+p['base'], "size=0x"+p['size'], p['path'])
            elif t=='r': log("--- ready ---")
        elif msg.get('type')=='error': log("ERR", msg.get('description'))
    sc.on('message', on_message)
    sc.load()
    log("waiting 3s...")
    import time; time.sleep(3)
    try: s.detach()
    except Exception: pass
    flush()
if __name__ == "__main__":
    main()
