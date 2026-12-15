import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_decrypt_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const k = Process.enumerateModules().find(m => m.name.toLowerCase()==='tch_kernal.arx');
const base = k.base;
send({type:'i', msg:'base='+base.toString(16)});

function readStr(p) {
  if (!p || p.isNull()) return '';
  try { let s = p.readUtf16String(60); if (s && s.length > 0) return s; } catch(e) {}
  try { let s = p.readCString(60); if (s) return s; } catch(e) {}
  return '';
}

let n = 0;
// sub_1c52c8f0 解密（密钥 rcx, 输出 rdx, 密文 r8）→ 返回明文指针
Interceptor.attach(base.add(0x52c8f0), {
  onEnter(args){
    this.cipher = args[2];
  },
  onLeave(retval){
    if (n++ >= 60) return;
    let cipher = readStr(this.cipher);
    let plain = readStr(retval);
    if (plain.length > 0) {
      send({type:'h', msg:'decrypt 明文=' + JSON.stringify(plain.slice(0,24))
        + '  密文=' + JSON.stringify(cipher.slice(0,12))});
    }
  }
});
send({type:'r'});
"""

def main():
    pid = int(sys.argv[1]) if len(sys.argv) > 1 else 0
    s = frida.attach(pid)
    log("attached %d" % s.pid)
    sc = s.create_script(JS)
    def onm(msg, data):
        if msg.get('type')=='send':
            p = msg['payload']; t = p.get('type')
            if t=='i': log("INFO "+p['msg'])
            elif t=='h': log(p['msg'])
            elif t=='r': log("--- READY, 请【重开图纸】 ---")
        elif msg.get('type')=='error': log("ERR "+msg.get('description'))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
