# -*- coding: utf-8 -*-
"""
CADCraft 天正符号类精确几何 dump（合并三样，一次跑齐）。

三样：
  1. TCH_SHEET 表格真实列宽(+0x58)/行高(+0x20) —— 回填 CADCraft 固定网格。
  2. TCH_DRAWINGINDEX 索引图名：圆心(+0x170 Point3d)、半径(+0x188)、引线长度(GetLeaderLen)。
  3. TCH_COMPOSING 做法引注：方向向量(+0x178 起)、引线水平腿(+0x1d0)/垂直腿(+0x1b0)。

sys24x64/tch_kernal.arx（AutoCAD 2022 = acdb24.dll）。RVA 由 sys25 地址 -0x2230 换算：
  * 索引图名 GetLeaderLen      sys25 0x1c360e40 -> sys24 rva 0x35ec10
  * 索引图名 ExplodeOrDraw2d   sys25 0x1c3493e0 -> sys24 rva 0x3471b0
  * 做法引注 ExplodeOrDraw2d   sys25 0x1c346880 -> sys24 rva 0x344650

Run (foreground only; background scripts get killed):
    python "E:\\my soft\\CADCraft\\investigation\\frida_dump_all.py"

Then in AutoCAD: ZOOM E Enter (or REGEN). Output -> frida_dump_all_out.txt.
Send that file's content back to me.
"""

import sys, io, time, json

try:
    import frida
except ImportError:
    print("Frida not installed. Run:  pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_dump_all_out.txt"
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
    if (m.size !== SYS24_SIZE) {
        send({ type: 'w', msg: 'size ' + m.size + ' != sys24 ' + SYS24_SIZE +
              ' -> RVA below calibrated for sys24/AutoCAD 2022.' });
    }

    var R = {
        // table (TCH_SHEET)
        sheet_dwgInFields: 0x2b5740,
        sheet_ExplodeOrDraw2d: 0x2ad910,
        GetColumn: 0x2ae500,
        GetColumnWidth: 0x2ae5d0,
        GetColumnNum: 0x2ae510,
        GetRow: 0x2aec00,
        GetRowHeight: 0x2aec20,
        GetRowNum: 0x2aece0,
        // drawing-index (TCH_DRAWINGINDEX)
        di_ExplodeOrDraw2d: 0x34ab40,
        di_GetLeaderLen: 0x362400,
        di_GetRadius: 0x363c90,
        // composing (TCH_COMPOSING)
        comp_ExplodeOrDraw2d: 0x348030,
        // elevation (TCH_ELEVATION)
        elev_ExplodeOrDraw2d: 0x34f910
    };

    var GetColumnNum   = new NativeFunction(base.add(R.GetColumnNum),   'int',     ['pointer']);
    var GetRowNum      = new NativeFunction(base.add(R.GetRowNum),      'int',     ['pointer']);
    var GetColumn      = new NativeFunction(base.add(R.GetColumn),      'pointer', ['pointer', 'int']);
    var GetRow         = new NativeFunction(base.add(R.GetRow),         'pointer', ['pointer', 'int']);
    var GetColumnWidth = new NativeFunction(base.add(R.GetColumnWidth), 'double',  ['pointer', 'int']);
    var GetRowHeight   = new NativeFunction(base.add(R.GetRowHeight),   'double',  ['pointer', 'int']);
    var GetLeaderLen   = new NativeFunction(base.add(R.di_GetLeaderLen),'double',  ['pointer']);
    var GetRadius      = new NativeFunction(base.add(R.di_GetRadius),   'double',  ['pointer', 'int']);

    function rdDbl(p) { try { return p.readDouble(); } catch (e) { return null; } }
    function rdPtr(p) { try { return p.readPointer(); } catch (e) { return null; } }

    function readList(listObj) {
        var b = rdPtr(listObj.add(0x20));
        var e = rdPtr(listObj.add(0x28));
        if (!b || !e || b.isNull() || e.isNull()) return null;
        var diff;
        try { diff = e.sub(b).toInt32(); } catch (err) { return null; }
        if (diff < 0 || diff % 8 !== 0) return null;
        var n = diff / 8;
        if (n < 1 || n > 5000) return null;
        var elems = [];
        for (var i = 0; i < n; i++) elems.push(rdPtr(b.add(i * 8)));
        return { n: n, elems: elems };
    }

    function findBase(t) {
        var cands = [t, t.sub(0x18), t.add(0x18), t.sub(0x20), t.add(0x20)];
        var seen = {};
        for (var k = 0; k < cands.length; k++) {
            var c = cands[k];
            var key = c.toString();
            if (seen[key]) continue;
            seen[key] = 1;
            var cc = readList(c.add(0x258));
            var rc = readList(c.add(0x298));
            if (cc && rc && cc.n >= 1 && cc.n <= 200 && rc.n >= 1 && rc.n <= 1000) return c;
        }
        return null;
    }

    var sheetSeen = {}, diSeen = {}, compSeen = {}, elevSeen = {};

    // ---- 1. table ----
    function dumpSheet(t) {
        var B = findBase(t);
        if (B === null) return;
        var key = B.toString();
        if (sheetSeen[key]) return;
        sheetSeen[key] = 1;
        var nCols = -1, nRows = -1;
        try { nCols = GetColumnNum(B); } catch (e) {}
        try { nRows = GetRowNum(B); } catch (e) {}
        var cols = readList(B.add(0x258));
        var rows = readList(B.add(0x298));
        if (nCols < 1 || nCols > 200) nCols = cols ? cols.n : -1;
        if (nRows < 1 || nRows > 1000) nRows = rows ? rows.n : -1;
        if (nCols < 1 || nRows < 1) return;
        var colW = [], rowH = [];
        for (var i = 0; i < nCols && i < 256; i++) {
            var v = null;
            try { v = GetColumnWidth(B, i); } catch (e) {}
            if (v === null && cols && i < cols.elems.length) v = rdDbl(cols.elems[i].add(0x58));
            colW.push(v);
        }
        for (var j = 0; j < nRows && j < 1000; j++) {
            var w = null;
            try { w = GetRowHeight(B, j); } catch (e) {}
            if (w === null && rows && j < rows.elems.length) w = rdDbl(rows.elems[j].add(0x20));
            rowH.push(w);
        }
        send({ type: 'sheet', loc: [rdDbl(B.add(0x330)), rdDbl(B.add(0x338))],
               nCols: nCols, nRows: nRows, colW: colW, rowH: rowH });
    }

    // ---- 2. drawing-index ----
    function dumpDrawingIndex(t) {
        var key = t.toString();
        if (diSeen[key]) return;
        diSeen[key] = 1;
        var cx = rdDbl(t.add(0x160)), cy = rdDbl(t.add(0x168));
        // GetLeaderLen/GetRadius 读完整对象的字段（this+0xe0 XDataMap / +0x190 半径基础值），
        // ExplodeOrDraw2d 的 this 可能是 TEntityBase 子对象(±0x18)。多候选探测。
        var cands = [t, t.sub(0x18), t.add(0x18), t.sub(0x20), t.add(0x20)];
        var ll = null, rr = null;
        for (var k = 0; k < cands.length; k++) {
            try {
                var v = GetLeaderLen(cands[k]);
                if (v !== null && Number.isFinite(v) && v > 0 && ll === null) { ll = v; }
            } catch (e) {}
            try {
                var rv = GetRadius(cands[k], 0);
                if (rv !== null && Number.isFinite(rv) && rv > 0 && rr === null) { rr = rv; }
            } catch (e) {}
        }
        var dbg = [];
        for (var off = 0x160; off <= 0x1b0; off += 8) dbg.push(off.toString(16) + '=' + (rdDbl(t.add(off))));
        send({ type: 'di', center: [cx, cy], radius: rr, leaderLen: ll, dbg: dbg });
    }

    // ---- 3. composing ----
    function dumpComposing(t) {
        var key = t.toString();
        if (compSeen[key]) return;
        compSeen[key] = 1;
        // 方向向量 + 引线两腿：dump 0x170..0x1d8 的 double
        var dbg = [];
        for (var off = 0x170; off <= 0x1d8; off += 8) dbg.push(off.toString(16) + '=' + (rdDbl(t.add(off))));
        send({ type: 'comp', dbg: dbg });
    }

    // ---- 4. elevation ----
    function dumpElevation(t) {
        var key = t.toString();
        if (elevSeen[key]) return;
        elevSeen[key] = 1;
        // 顶点(+0x178/0x180)、字高(+0x188)、基线(+0x190)、引线(+0x1a0)：dump 0x160..0x1b0
        var dbg = [];
        for (var off = 0x160; off <= 0x1b0; off += 8) dbg.push(off.toString(16) + '=' + (rdDbl(t.add(off))));
        send({ type: 'elev', dbg: dbg });
    }

    Interceptor.attach(base.add(R.sheet_dwgInFields), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpSheet(this.t); } catch (e) {} } });
    Interceptor.attach(base.add(R.sheet_ExplodeOrDraw2d), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpSheet(this.t); } catch (e) {} } });
    Interceptor.attach(base.add(R.di_ExplodeOrDraw2d), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpDrawingIndex(this.t); } catch (e) {} } });
    Interceptor.attach(base.add(R.comp_ExplodeOrDraw2d), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpComposing(this.t); } catch (e) {} } });
    Interceptor.attach(base.add(R.elev_ExplodeOrDraw2d), { onEnter: function (a) { this.t = a[0]; }, onLeave: function () { try { dumpElevation(this.t); } catch (e) {} } });

    send({ type: 'ready', msg: 'hooks set. Trigger with ZOOM E / REGEN (or reopen drawing).' });
}
'''


def fmt(v):
    return "?" if v is None else ("%.4f" % v if isinstance(v, float) else str(v))


def main():
    log("=" * 60)
    log("CADCraft 天正符号类精确几何 dump（表格列宽/行高 + 索引图名引线 + 做法引注方向）")
    log("sys24x64/tch_kernal.arx (AutoCAD 2022). 单位为图纸单位（×图元比例=mm）。")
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
            log("      powershell Start-Process python -ArgumentList 'frida_dump_all.py' -Verb RunAs")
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
            elif t == "w":
                log("[warn]", p["msg"])
            elif t == "fatal":
                log("FATAL:", p["msg"]); state["fatal"] = True
            elif t == "ready":
                log("READY:", p.get("msg", ""))
                log("")
                log(">>> 在天正里输入 ZOOM E 回车（或 REGEN / 重开图纸），抓取最多 180s ...")
                log("    （Ctrl+C 提前停）")
            elif t == "sheet":
                log("")
                log("=== SHEET loc=(%.4f,%.4f) cols=%d rows=%d ===" % (
                    p["loc"][0] or float("nan"), p["loc"][1] or float("nan"),
                    p["nCols"], p["nRows"]))
                log("  colWidths = [" + ", ".join(fmt(v) for v in p["colW"]) + "]")
                log("  rowHeights= [" + ", ".join(fmt(v) for v in p["rowH"]) + "]")
                log("  JSON: " + json.dumps({"sheet": {"loc": p["loc"], "nCols": p["nCols"],
                      "nRows": p["nRows"], "colW": p["colW"], "rowH": p["rowH"]}}))
                flush()
            elif t == "di":
                log("")
                log("=== DRAWINGINDEX center=(%s,%s) radius=%s leaderLen=%s ===" % (
                    fmt(p["center"][0]), fmt(p["center"][1]), fmt(p["radius"]), fmt(p["leaderLen"])))
                log("  dbg(0x160..0x1a0): " + " ".join(p["dbg"]))
                log("  JSON: " + json.dumps({"di": {"center": p["center"], "radius": p["radius"], "leaderLen": p["leaderLen"]}}))
                flush()
            elif t == "comp":
                log("")
                log("=== COMPOSING dbg(0x170..0x1d8) ===")
                log("  " + " ".join(p["dbg"]))
                flush()
            elif t == "elev":
                log("")
                log("=== ELEVATION dbg(0x160..0x1b0) ===")
                log("  " + " ".join(p["dbg"]))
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
    log(">>> 请把 frida_dump_all_out.txt 的内容发我 <<<")
    flush()


if __name__ == "__main__":
    main()
