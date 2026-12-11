import frida, sys
pid = int(sys.argv[1]) if len(sys.argv) > 1 else 37700
session = frida.attach(pid)
script = session.create_script(r'''
var tch = Process.getModuleByName("tch_kernal.arx").base;
var exps = Process.getModuleByName("tch_kernal.arx").enumerateExports();
var kw = ["Sheet", "Column", "GridCell", "GridStyle", "GridRange", "Divider"];
for (var i=0;i<exps.length;i++) {
    var n = exps[i].name;
    for (var k=0;k<kw.length;k++) {
        if (n.indexOf(kw[k])>=0) { send(n + " @ " + exps[i].address + " (base=" + tch + ")"); break; }
    }
}
send("=== done ===");
''')
def on_msg(m,d):
    if m['type']=='send': print(m['payload'])
script.on('message', on_msg)
script.load()
import time; time.sleep(3)
