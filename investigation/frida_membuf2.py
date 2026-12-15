import frida, time, io, sys
sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
OUT = r"E:\my soft\CADCraft\investigation\frida_membuf2_out.txt"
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
    this.bitpos = -1; this.idx = -1; this.bitoff = -1;
    this.datap = 0; this.bufbase = 0; this.p0x38 = 0;
    try {
      this.bitpos = this.filer.add(0x1b8).readS64();
      this.idx = this.filer.add(0x40).readU32();
      this.bitoff = this.filer.add(0x10).readU32();
      this.datap = this.filer.add(0x38).readPointer();
      this.bufbase = this.filer.add(0x48).readPointer();
    } catch(e) {}
  },
  onLeave(ret){
    const n = count++;
    let units = [];
    try {
      const p = this.out.readPointer();
      const s = p.readUtf16String(40);
      for (let i = 0; i < Math.min(s.length, 16); i++) units.push(s.charCodeAt(i).toString(16));
    } catch(e) {}
    const isCipher = units.length >= 4 && (
        (parseInt(units[0],16) >= 0x190 && parseInt(units[0],16) <= 0x1e0) ||
        (parseInt(units[0],16) >= 0xd0 && parseInt(units[0],16) <= 0xe9));
    // 只 dump flag>=0x190 的密文（flag=37/39/43），这是收口目标
    const isHighCipher = units.length >= 4 && parseInt(units[0],16) >= 0x190;
    if (!isHighCipher) return;
    // 精确读 datap + bitpos/8 附近（readString 读内容的字节位置）
    let bytes = [];
    let codes16 = [];
    let bytesIdx = [];
    try {
      const bp = this.bitpos >= 0 ? Math.floor(this.bitpos / 8) : 0;
      const base1 = this.datap.add(bp - 4);
      for (let i = 0; i < 48; i++) bytes.push(base1.add(i).readU8().toString(16).padStart(2,'0'));
      for (let i = 0; i < 12; i++) codes16.push(base1.add(i*2).readU16().toString(16));
      const base2 = this.datap.add(this.idx - 2);
      for (let i = 0; i < 24; i++) bytesIdx.push(base2.add(i).readU8().toString(16).padStart(2,'0'));
    } catch(e) {}
    send({type:'h', msg:'#'+n+' bitpos='+this.bitpos+' idx='+this.idx+' bitoff='+this.bitoff
      + ' datap='+this.datap.toString(16)
      + ' units='+units.join(' ')
      + '\n    @bitpos/8: '+bytes.join(' ')
      + '\n    u16@bitpos/8: '+codes16.join(' ')
      + '\n    @idx: '+bytesIdx.join(' ')});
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
