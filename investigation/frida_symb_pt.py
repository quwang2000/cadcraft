# -*- coding: utf-8 -*-
"""
CADCraft 天正符号类文字定位/竖线长度 dump（做法引注 + 标高）。

目的：拿到做法引注的「竖线两端」精确坐标，解决文字上移/下移 + 竖向引线长度问题；
      同时拿标高文字位置的精确偏移。

sys24x64/tch_kernal.arx（AutoCAD 2022 = acdb24.dll）。

做法引注 TDbSymbComposing::ExplodeOrDraw2d（rva 0x348030）伪代码：
    ??0TGGeLine(竖线, this+0x168, this+0x180, 0)
  => PointA(圆点) = [this+0x168] X/Y/Z，PointB(文字块中心) = [this+0x180] X/Y/Z
  竖线长度 = PointB.Y - PointA.Y（这是静态读不到的运行时值）

标高 TDbSymbElevation::ExplodeOrDraw2d（rva 0x34f910）：
  文字位置 = GetWcsTextPt = ECS 原点 + [this+0x1c8]/[this+0x1c0]×图元比例

Run (foreground only; background scripts get killed):
    python "E:\\my soft\\CADCraft\\investigation\\frida_symb_pt.py"

Then in AutoCAD: ZOOM E Enter (or REGEN). Output -> frida_symb_pt_out.txt.
Send that file's content back to me.
"""

import sys, io, time

try:
    import frida
except ImportError:
    print("Frida not installed. Run:  pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_symb_pt_out.txt"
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
var m = Process.enumerateModules().find(function (x) {
    return x.name.toLowerCase() === MODULE_NAME;
});
if (!m) {
    send({ type: 'fatal', msg: 'tch_kernal.arx not loaded. Open a drawing in AutoCAD 2022 first.' });
} else {
    var base = m.base;
    send({ type: 'i', msg: 'base=' + base.toString(16) + ' size=' + m.size });

    function rd(p, off) {
        try { return p.add(off).readDouble(); } catch (e) { return null; }
    }
    function d3(p, off) {  // Point3d = 3×double
        return [rd(p, off), rd(p, off + 8), rd(p, off + 16)];
    }
    function fmt(v) {
        if (v === null || v === undefined) return '?';
        if (Number.isFinite(v)) return v.toFixed(3);
        return String(v);
    }
    // 从一组候选 this 里挑出「PointA/PointB 都像坐标」的那个（圆点几十~几十万 mm，
    // 文字块中心 Y 比圆点 Y 大 => 竖线向上）。
    function findComposing(t) {
        var cands = [t, t.sub(0x18), t.add(0x18), t.sub(0x20), t.add(0x20)];
        for (var k = 0; k < cands.length; k++) {
            var c = cands[k];
            var A = d3(c, 0x168);
            var B = d3(c, 0x180);
            if (A[0] !== null && B[0] !== null && Number.isFinite(A[0]) && Number.isFinite(B[0])
                && Math.abs(A[0]) > 1000 && Math.abs(A[0]) < 1e8
                && Math.abs(B[0]) > 1000 && Math.abs(B[0]) < 1e8) {
                return { base: c, A: A, B: B };
            }
        }
        return null;
    }

    var compSeen = {};
    function dumpComposing(t) {
        var r = findComposing(t);
        if (!r) return;
        var key = r.base.toString() + '|' + r.A[0];
        if (compSeen[key]) return;
        compSeen[key] = 1;
        var dy = r.B[1] - r.A[1];  // 竖线长度（Y 差）
        // 字高/图元比例/行距比例：多候选扫 0x140..0x1d0
        var field = {};
        for (var off = 0x140; off <= 0x1d0; off += 8) {
            field[off.toString(16)] = rd(r.base, off);
        }
        send({
            type: 'comp',
            thisp: r.base.toString(16),
            A: r.A, B: r.B, dy: dy,
            h140: fmt(rd(r.base, 0x140)), h150: fmt(rd(r.base, 0x150)),
            h158: fmt(rd(r.base, 0x158)), h160: fmt(rd(r.base, 0x160)),
            h1c0: fmt(rd(r.base, 0x1c0)), h1c8: fmt(rd(r.base, 0x1c8)),
            h1d0: fmt(rd(r.base, 0x1d0))
        });
    }

    var elevSeen = {};
    function dumpElevation(t) {
        var key = t.toString();
        if (elevSeen[key]) return;
        elevSeen[key] = 1;
        // 顶点 + 文字位置偏移字段（GetWcsTextPt 用 +0x1c8/+0x1c0）
        var out = {};
        for (var off = 0x150; off <= 0x200; off += 8) {
            var v = rd(t, off);
            if (v !== null) out[off.toString(16)] = fmt(v);
        }
        send({ type: 'elev', thisp: t.toString(16), f: out });
    }

    Interceptor.attach(base.add(0x348030), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpComposing(this.t); } catch (e) {} } });
    Interceptor.attach(base.add(0x34f910), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpElevation(this.t); } catch (e) {} } });
    send({ type: 'ready', msg: 'hooks set. Trigger with ZOOM E / REGEN (or reopen drawing).' });
}
'''


def main():
    log("=" * 60)
    log("天正符号类 文字定位/竖线长度 dump（做法引注 + 标高）")
    log("sys24x64/tch_kernal.arx (AutoCAD 2022)")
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
            log("  - 若 acad.exe 是管理员权限，提权重跑：")
            log("      powershell Start-Process python -ArgumentList 'frida_symb_pt.py' -Verb RunAs")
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
                log(">>> 在天正里输入 ZOOM E 回车（或 REGEN / 重开图纸），抓取最多 180s ...")
                log("    （Ctrl+C 提前停）")
            elif t == "comp":
                log("")
                log("=== COMPOSING this=0x%s ===" % p["thisp"])
                log("  PointA(圆点)   = (%.3f, %.3f, %.3f)" % (p["A"][0], p["A"][1], p["A"][2]))
                log("  PointB(文字块) = (%.3f, %.3f, %.3f)" % (p["B"][0], p["B"][1], p["B"][2]))
                log("  >>> 竖线长度 dy = %.3f 图纸单位" % p["dy"])
                log("  字段: +0x140=%s +0x150=%s +0x158=%s +0x160=%s" % (p["h140"], p["h150"], p["h158"], p["h160"]))
                log("        +0x1c0=%s +0x1c8=%s +0x1d0=%s" % (p["h1c0"], p["h1c8"], p["h1d0"]))
                flush()
            elif t == "elev":
                log("")
                log("=== ELEVATION this=0x%s ===" % p["thisp"])
                log("  " + " ".join("+0x%s=%s" % (k, v) for k, v in p["f"].items()))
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
    log(">>> 请把 frida_symb_pt_out.txt 的内容发我 <<<")
    flush()


if __name__ == "__main__":
    main()
