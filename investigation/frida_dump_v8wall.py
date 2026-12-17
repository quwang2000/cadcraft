# -*- coding: utf-8 -*-
"""
CADCraft 天正 V8 墙几何 dump（大通湖建筑物.dwg，sys24/AutoCAD 2022）。

Hook TDbWall::dwgInFields（sys24 RVA 0x1db700），dump this 对象内存里
TWallData(+0x130) 附近的 double，找墙几何（起点/终点/高度 = 坐标 mm）。

墙几何 = TWallData @+0x130，构造收 TADSGePoint3d×2 + double（起点/终点/高度）。

Run (foreground only):
    python "E:\\my soft\\CADCraft\\investigation\\frida_dump_v8wall.py"

Then in AutoCAD reopen 大通湖建筑物.dwg (or ZOOM E) to trigger dwgInFields.
Output -> frida_dump_v8wall_out.txt. Send it back.
"""

import sys, io, time, json

try:
    import frida
except ImportError:
    print("Frida not installed. Run:  pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_dump_v8wall_out.txt"
buf = io.StringIO()


def log(*a):
    s = " ".join(str(x) for x in a)
    print(s)
    buf.write(s + "\n")


def flush():
    try:
        with open(OUT, "w", encoding="utf-8") as f:
            f.write(buf.getvalue())
    except Exception as e:
        print("flush error:", e)


JS = r'''
'use strict';

var MODULE_NAME = 'tch_kernal.arx';
var SYS24_SIZE  = 10491904;

var m = Process.enumerateModules().find(function (x) {
    return x.name.toLowerCase() === MODULE_NAME;
});

if (!m) {
    send({ type: 'fatal', msg: 'tch_kernal.arx not loaded. Open a drawing in AutoCAD 2022 (TArch30V1 profile) first.' });
} else {
    var base = m.base;
    send({ type: 'i', msg: 'module=' + m.path });
    send({ type: 'i', msg: 'base=' + base.toString(16) + ' size=' + m.size });

    // sys24 RVA
    var R = {
        wall_dwgInFields: 0x1db700
    };

    function rdDbl(p) { try { return p.readDouble(); } catch (e) { return null; } }

    var seen = {};
    var seq = 0;

    function dumpWall(t) {
        if (seq >= 40) return;
        var key = t.toString();
        if (seen[key]) return;
        seen[key] = 1;

        // TWallData @+0x130：起点 Point3d(x,y,z) + 终点 Point3d(x,y,z) + 高度 double。
        // dump this+0x100..0x1c0 的所有 double，找几十~几百米 mm 的坐标。
        var dbg = [];
        var big = [];
        for (var off = 0x100; off <= 0x1c0; off += 8) {
            var v = rdDbl(t.add(off));
            dbg.push('0x' + off.toString(16) + '=' + (v === null ? '?' : v.toFixed(2)));
            if (v !== null && Number.isFinite(v) && Math.abs(v) > 50.0 && Math.abs(v) < 1e7) {
                big.push('0x' + off.toString(16) + '=' + v.toFixed(2));
            }
        }
        seq++;
        send({ type: 'wall', thisp: t.toString(), big: big, dbg: dbg });
    }

    Interceptor.attach(base.add(R.wall_dwgInFields), {
        onEnter: function (args) { this.t = args[0]; },
        onLeave: function (retval) {
            try { dumpWall(this.t); } catch (e) {}
        }
    });

    send({ type: 'ready', msg: 'hook set on TDbWall::dwgInFields. Reopen 大通湖建筑物.dwg (or ZOOM E).' });
}
'''


def main():
    log("=" * 60)
    log("CADCraft 天正 V8 墙几何 dump（sys24/AutoCAD 2022）")
    log("=" * 60)
    target = sys.argv[1] if len(sys.argv) > 1 else "acad.exe"
    log("attaching to:", target)
    session = None
    try:
        session = frida.attach(int(target))
    except Exception:
        pass
    if session is None:
        try:
            session = frida.attach(target)
        except Exception as e:
            log("ATTACH FAILED:", type(e).__name__, str(e))
            log("  - AutoCAD 2022 (acad.exe) 在跑吗？")
            log("  - 若 acad.exe 是管理员权限，用提权重跑：")
            log("      powershell Start-Process python -ArgumentList 'frida_dump_v8wall.py' -Verb RunAs")
            flush()
            return
    log("attached to pid", session.pid)

    state = {"fatal": False}

    def on_message(msg, data):
        if msg.get("type") == "send":
            p = msg["payload"]
            t = p.get("type")
            if t == "i":
                log("INFO", p["msg"])
            elif t == "fatal":
                log("FATAL:", p["msg"]); state["fatal"] = True
            elif t == "ready":
                log("READY:", p.get("msg", ""))
                log("")
                log(">>> 重开 大通湖建筑物.dwg（或 ZOOM E），抓取最多 180s ...")
                log("    （Ctrl+C 提前停）")
            elif t == "wall":
                log("")
                log("=== WALL this=" + p["thisp"] + " ===")
                log("  大坐标(>50mm): " + (" ".join(p["big"]) if p["big"] else "(无)"))
                log("  dbg: " + " ".join(p["dbg"]))
                flush()
        elif msg.get("type") == "error":
            log("SCRIPT ERROR:", msg.get("description")); flush()

    script = session.create_script(JS)
    script.on("message", on_message)
    script.load()

    deadline = time.time() + 180
    try:
        while time.time() < deadline and not state["fatal"]:
            time.sleep(0.5)
    except KeyboardInterrupt:
        log("interrupted by user")
    finally:
        try:
            session.detach()
        except Exception:
            pass

    log("")
    log("=== done ===")
    log("Output written to: " + OUT)
    log(">>> 请把 frida_dump_v8wall_out.txt 的内容发我 <<<")
    flush()


if __name__ == "__main__":
    main()
