import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_membuf_out.txt"
def log(s):
    print(s, flush=True)
    with open(OUT, "a", encoding="utf-8") as f: f.write(s + "\n")

JS = r"""
'use strict';
const acdb = Process.enumerateModules().find(m => m.name.toLowerCase()==='acdb24.dll');
if (!acdb) { send({type:'i', msg:'acdb24.dll 未找到'}); }
const readString = acdb.base.add(0x37290);
send({type:'i', msg:'acdb24 base='+acdb.base.toString(16)+' readString='+readString.toString(16)});

let count = 0;
Interceptor.attach(readString, {
  onEnter(args){
    this.filer = args[0];
    this.out = args[1];
    this.bitpos = -1; this.idx = -1; this.bitoff = -1; this.datap = 0;
    try {
      this.bitpos = this.filer.add(0x1b8).readS64();
      this.idx = this.filer.add(0x40).readU32();
      this.bitoff = this.filer.add(0x10).readU32();
      this.datap = this.filer.add(0x38).readPointer();
    } catch(e) {}
  },
  onLeave(ret){
    const n = count++;
    // 读出字符串 code unit
    let units = [];
    try {
      const p = this.out.readPointer();
      const s = p.readUtf16String(40);
      for (let i = 0; i < Math.min(s.length, 14); i++) units.push(s.charCodeAt(i).toString(16));
    } catch(e) {}
    const isCipher = units.length >= 4 && (
        (parseInt(units[0],16) >= 0x190 && parseInt(units[0],16) <= 0x1e0) ||
        (parseInt(units[0],16) >= 0xd0 && parseInt(units[0],16) <= 0xe9));
    // 前 40 次无条件打印（诊断是否触发），之后只打印密文
    if (n < 40 || isCipher) {
      let bytes = [];
      try {
        const base = this.datap.add(this.idx & ~7);
        for (let i = 0; i < 40; i++) bytes.push(base.add(i).readU8().toString(16).padStart(2,'0'));
      } catch(e) {}
      send({type:'h', msg:'#'+n+' readString bitpos='+this.bitpos+' idx='+this.idx+' bitoff='+this.bitoff
        + ' datap='+this.datap.toString(16)
        + (isCipher ? ' [密文]' : '')
        + ' units='+units.join(' ')
        + '\n    memBytes: '+bytes.join(' ')});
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
        elif msg.get('type')=='error': log("ERR "+msg.get('description')+' '+str(msg.get('stack','')))
    sc.on('message', onm)
    sc.load()
    log("loaded, 120s 窗口（需重开图纸）...")
    for i in range(24): time.sleep(5)
    s.detach()
    log("=== done ===")
main()
