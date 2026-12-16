# -*- coding: utf-8 -*-
"""
CADCraft TCH_SHEET column-width / row-height dumper (Frida).

Attaches to AutoCAD 2022 (acad.exe), hooks TDbSheet::dwgInFields +
TDbSheet::ExplodeOrDraw2d, and dumps the REAL per-column widths and per-row
heights of every Tianzheng table (TCH_SHEET) in the drawing.

Verified reverse-engineering facts this script relies on (sys24x64/tch_kernal.arx,
AutoCAD 2022 = acdb24.dll):
  * colWidth  = TSheetColumn object + 0x58 (double, drawing units)
  * rowHeight = TSheetRow    object + 0x20 (double, drawing units)
  * TDbSheet column list = this + 0x258, row list = this + 0x298
    (TDPtrList: begin pointer @ +0x20, end pointer @ +0x28, 8-byte elements)
  * TDbSheet location   = this + 0x330 (WCS, drawing units)
  * getter RVAs (runtime base + rva): GetColumn=0x2ae500, GetColumnWidth=0x2ae5d0,
    GetColumnNum=0x2ae510, GetRow=0x2aec00, GetRowHeight=0x2aec20,
    GetRowNum=0x2aece0, dwgInFields=0x2b5740, ExplodeOrDraw2d=0x2ad910.

The script uses BOTH:
  (1) NativeFunction calls to the real getters (most robust), and
  (2) a pure memory dump of the TDPtrList containers (+0x258 / +0x298) reading
      +0x58 / +0x20 directly -- used as an independent cross-check of the offsets.

Run (foreground, NOT background -- background scripts get killed):
    python "E:\\my soft\\CADCraft\\investigation\\frida_sheet.py"

Then in AutoCAD type  ZOOM  E  Enter  (or REGEN), or reopen the drawing, to
trigger the hooks. Output is written to frida_sheet_out.txt (English only, to
avoid GBK console errors). Send that file's content back for backfilling CADCraft.

If acad.exe is running elevated and attach fails with PermissionDeniedError,
re-run elevated:
    powershell Start-Process python -ArgumentList 'frida_sheet.py' -Verb RunAs
"""

import sys, io, time, json

try:
    import frida
except ImportError:
    print("Frida not installed. Run:  pip install frida-tools frida")
    sys.exit(1)

OUT = r"E:\my soft\CADCraft\investigation\frida_sheet_out.txt"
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
var SYS24_SIZE  = 10491904;   // sys24x64 (AutoCAD 2022). sys25 is 10503168.

var m = Process.enumerateModules().find(function (x) {
    return x.name.toLowerCase() === MODULE_NAME;
});

if (!m) {
    send({ type: 'fatal',
           msg: 'tch_kernal.arx not loaded. Open a drawing in AutoCAD 2022 ' +
                '(TArch30V1 profile) so the module loads, then re-run.' });
} else {
    var base = m.base;
    send({ type: 'i', msg: 'module=' + m.path });
    send({ type: 'i', msg: 'base=' + base.toString(16) + ' size=' + m.size });
    if (m.size !== SYS24_SIZE) {
        send({ type: 'w', msg: 'module size ' + m.size + ' != sys24 ' + SYS24_SIZE +
              ' -> offsets below are calibrated for sys24 / AutoCAD 2022.' });
    }

    // getter RVAs (relative to tch_kernal.arx base, sys24x64)
    var R = {
        GetColumn:       0x2ae500,
        GetColumnWidth:  0x2ae5d0,
        GetColumnNum:    0x2ae510,
        GetLocation:     0x2ae930,
        GetRow:          0x2aec00,
        GetRowHeight:    0x2aec20,
        GetRowNum:       0x2aece0,
        dwgInFields:     0x2b5740,
        ExplodeOrDraw2d: 0x2ad910
    };

    // MSVC x64: 'this' is the first register argument (RCX).
    var GetColumnNum   = new NativeFunction(base.add(R.GetColumnNum),   'int',     ['pointer']);
    var GetRowNum      = new NativeFunction(base.add(R.GetRowNum),      'int',     ['pointer']);
    var GetColumn      = new NativeFunction(base.add(R.GetColumn),      'pointer', ['pointer', 'int']);
    var GetRow         = new NativeFunction(base.add(R.GetRow),         'pointer', ['pointer', 'int']);
    var GetColumnWidth = new NativeFunction(base.add(R.GetColumnWidth), 'double',  ['pointer', 'int']);
    var GetRowHeight   = new NativeFunction(base.add(R.GetRowHeight),   'double',  ['pointer', 'int']);

    function rdDbl(p) { try { return p.readDouble(); } catch (e) { return null; } }
    function rdPtr(p) { try { return p.readPointer(); } catch (e) { return null; } }

    // TDPtrList container: begin@+0x20, end@+0x28 (8-byte element pointers).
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
        return { n: n, begin: b, elems: elems };
    }

    // dwgInFields hands us the complete TDbSheet object; ExplodeOrDraw2d may hand
    // us the TEntityBase subobject at +0x18. Probe a few candidates and pick the
    // one whose column/row lists look sane.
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
            if (cc && rc && cc.n >= 1 && cc.n <= 200 && rc.n >= 1 && rc.n <= 1000) {
                return c;
            }
        }
        return null;
    }

    function looksLikePtr(p) {
        try { var v = p.readPointer(); if (v.isNull()) return false; v.readU8(); return true; }
        catch (e) { return false; }
    }

    // Diagnostic: runs of pointer-aligned pointers inside this+0x000..0x400.
    // Useful to double-check the +0x258/+0x298 container offsets if they moved.
    function scanPtrRuns(t) {
        var runs = [], cur = null;
        for (var off = 0; off < 0x400; off += 8) {
            var isp = looksLikePtr(t.add(off));
            if (isp) {
                if (!cur) cur = { start: off, len: 0 };
                cur.len++;
            } else {
                if (cur) { if (cur.len >= 2) runs.push(cur); cur = null; }
            }
        }
        if (cur && cur.len >= 2) runs.push(cur);
        return runs.map(function (r) { return '0x' + r.start.toString(16) + 'x' + r.len; });
    }

    var dumped = {};
    var seq = 0;

    function dumpSheet(t) {
        if (seq >= 50) return;
        var B = findBase(t);
        if (B === null) {
            send({ type: 'w', msg: 'skip (no valid col/row list) this=' + t.toString() });
            return;
        }
        var key = B.toString();
        if (dumped[key]) return;
        dumped[key] = 1;

        var lx = rdDbl(B.add(0x330));
        var ly = rdDbl(B.add(0x338));
        var lz = rdDbl(B.add(0x340));

        var nCols = -1, nRows = -1;
        try { nCols = GetColumnNum(B); } catch (e) {}
        try { nRows = GetRowNum(B); } catch (e) {}

        var cols = readList(B.add(0x258));  // TDPtrList of TSheetColumn
        var rows = readList(B.add(0x298));  // TDPtrList of TSheetRow

        if (nCols < 1 || nCols > 200) nCols = cols ? cols.n : -1;
        if (nRows < 1 || nRows > 1000) nRows = rows ? rows.n : -1;
        if (nCols < 1 || nRows < 1) {
            send({ type: 'w', msg: 'skip: bad counts cols=' + nCols + ' rows=' + nRows +
                  ' base=' + B.toString() });
            return;
        }

        var colW_field = [], colW_mem = [], colW_getter = [];
        var rowH_field = [], rowH_mem = [], rowH_getter = [];

        for (var i = 0; i < nCols && i < 256; i++) {
            var fv = null, mv = null, gv = null;
            try { var c = GetColumn(B, i); if (c && !c.isNull()) fv = rdDbl(c.add(0x58)); } catch (e) {}
            if (cols && i < cols.elems.length && cols.elems[i] && !cols.elems[i].isNull())
                mv = rdDbl(cols.elems[i].add(0x58));
            try { gv = GetColumnWidth(B, i); } catch (e) {}
            colW_field.push(fv); colW_mem.push(mv); colW_getter.push(gv);
        }
        for (var j = 0; j < nRows && j < 1000; j++) {
            var fv = null, mv = null, gv = null;
            try { var r = GetRow(B, j); if (r && !r.isNull()) fv = rdDbl(r.add(0x20)); } catch (e) {}
            if (rows && j < rows.elems.length && rows.elems[j] && !rows.elems[j].isNull())
                mv = rdDbl(rows.elems[j].add(0x20));
            try { gv = GetRowHeight(B, j); } catch (e) {}
            rowH_field.push(fv); rowH_mem.push(mv); rowH_getter.push(gv);
        }

        var diag = null;
        if (seq === 0) diag = scanPtrRuns(B);

        seq++;
        send({
            type: 'sheet',
            seq: seq,
            thisp: t.toString(),
            basep: B.toString(),
            loc: [lx, ly, lz],
            nCols: nCols,
            nRows: nRows,
            colW_field: colW_field,
            colW_mem: colW_mem,
            colW_getter: colW_getter,
            rowH_field: rowH_field,
            rowH_mem: rowH_mem,
            rowH_getter: rowH_getter,
            diag: diag
        });
    }

    // Hook 1: fires when a TCH_SHEET entity is deserialized (drawing open/load).
    Interceptor.attach(base.add(R.dwgInFields), {
        onEnter: function (args) { this.t = args[0]; },
        onLeave: function (retval) {
            try { dumpSheet(this.t); } catch (e) { send({ type: 'w', msg: 'dumpSheet err: ' + e }); }
        }
    });

    // Hook 2: fires on regen / zoom extents (ZOOM E).
    Interceptor.attach(base.add(R.ExplodeOrDraw2d), {
        onEnter: function (args) { this.t = args[0]; },
        onLeave: function (retval) {
            try { dumpSheet(this.t); } catch (e) { send({ type: 'w', msg: 'dumpSheet err: ' + e }); }
        }
    });

    send({ type: 'ready',
           msg: 'hooks set on dwgInFields + ExplodeOrDraw2d. ' +
                'Trigger with ZOOM E / REGEN (or reopen the drawing).' });
}
'''


def fmt(v):
    if v is None:
        return "?"
    if isinstance(v, float):
        return "%.4f" % v
    return str(v)


def render_sheet(p):
    seq = p["seq"]
    loc = p["loc"]

    def pick(field, mem, getter):
        return field if field is not None else (mem if mem is not None else getter)

    colW = [pick(p["colW_field"][i], p["colW_mem"][i], p["colW_getter"][i])
            for i in range(p["nCols"])]
    rowH = [pick(p["rowH_field"][i], p["rowH_mem"][i], p["rowH_getter"][i])
            for i in range(p["nRows"])]

    log("")
    log("=== SHEET #%d ===" % seq)
    log("  this (hook arg)  = 0x%s" % p["thisp"])
    log("  base (TDbSheet)  = 0x%s" % p["basep"])
    log("  location (WCS)   = X=%.4f  Y=%.4f  Z=%.4f" % (
        loc[0] if loc[0] is not None else float("nan"),
        loc[1] if loc[1] is not None else float("nan"),
        loc[2] if loc[2] is not None else float("nan")))
    log("  columnCount      = %d" % p["nCols"])
    log("  rowCount         = %d" % p["nRows"])
    log("  colWidths        = [" + ", ".join(fmt(v) for v in colW) + "]")
    log("  rowHeights       = [" + ", ".join(fmt(v) for v in rowH) + "]")

    if any(v is not None for v in p["colW_getter"]):
        log("  colWidths(GetColumnWidth) = [" + ", ".join(fmt(v) for v in p["colW_getter"]) + "]")
    if any(v is not None for v in p["rowH_getter"]):
        log("  rowHeights(GetRowHeight)  = [" + ", ".join(fmt(v) for v in p["rowH_getter"]) + "]")
    if p.get("diag"):
        log("  ptrRuns(this+0..0x400)   = " + " ".join(p["diag"]))

    j = {
        "sheet": seq,
        "this": p["thisp"],
        "base": p["basep"],
        "location": {"x": loc[0], "y": loc[1], "z": loc[2]},
        "nCols": p["nCols"],
        "nRows": p["nRows"],
        "colWidths": colW,
        "rowHeights": rowH,
    }
    log("  JSON: " + json.dumps(j))
    flush()


def main():
    log("=" * 60)
    log("CADCraft TCH_SHEET column-width / row-height dumper")
    log("sys24x64/tch_kernal.arx (AutoCAD 2022). Values are in drawing units")
    log("(multiply by entity scale -- commonly 100 -- for mm).")
    log("=" * 60)

    target = sys.argv[1] if len(sys.argv) > 1 else "acad.exe"
    log("attaching to:", target)

    session = None
    try:
        session = frida.attach(int(target))
    except (ValueError, TypeError):
        pass
    except Exception as e:
        log("ATTACH FAILED:", type(e).__name__, str(e))

    if session is None:
        try:
            session = frida.attach(target)
        except Exception as e:
            log("ATTACH FAILED:", type(e).__name__, str(e))
            log("Hints:")
            log("  - Is AutoCAD 2022 (acad.exe) running?")
            log("  - If acad.exe is elevated, re-run elevated:")
            log("      powershell Start-Process python -ArgumentList 'frida_sheet.py' -Verb RunAs")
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
                log("FATAL:", p["msg"])
                state["fatal"] = True
            elif t == "ready":
                log("READY:", p.get("msg", ""))
                log("")
                log(">>> In AutoCAD type  ZOOM  E  Enter  (or REGEN),")
                log("    or reopen the drawing. Capturing for up to 180s ...")
                log("    (Press Ctrl+C to stop early.)")
            elif t == "sheet":
                render_sheet(p)
        elif msg.get("type") == "error":
            log("SCRIPT ERROR:", msg.get("description"))
            flush()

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
    log(">>> Please send me the content of frida_sheet_out.txt <<<")
    flush()


if __name__ == "__main__":
    main()
