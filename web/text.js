const PAGE = 1024;
const LARGE_PAGE = 2048;
const MAX_ID = 0xffffff;

function reserve(intervals, length, limit) {
    let start = 0, i = 0;
    for (; i < intervals.length; i++) {
        const next = intervals[i];
        if (start + length <= next.start) break;
        start = next.start + next.length;
    }
    if (start + length > limit) return null;
    const slot = { start, length };
    intervals.splice(i, 0, slot);
    return slot;
}

function pack(page, width, height) {
    const size = page.ctx.canvas.width;
    if (width > size || height > size) return null;
    for (const row of page.rows) {
        if (row.length !== height || row.free < width) continue;
        const slot = reserve(row.slots, width, size);
        if (slot) {
            row.free -= width;
            return { page, row, slot };
        }
    }
    const row = reserve(page.rows, height, size);
    if (!row) return null;
    row.slots = [];
    row.free = size - width;
    return { page, row, slot: reserve(row.slots, width, size) };
}

function span(lo, hi, scale) {
    const ratio = Math.min(scale, (LARGE_PAGE - 6) / (hi - lo + 2));
    const start = Math.floor((lo - 1) * ratio) - 2;
    const end = Math.ceil((hi + 1) * ratio) + 2;
    return { ratio, start, pixels: end - start };
}

export function makeText(h) {
    const runs = new Map();
    const pages = new Set();
    let nextId = 0;
    let probe;

    function surface(size) {
        const canvas = h.canvas.ownerDocument.createElement("canvas");
        canvas.width = canvas.height = size;
        const ctx = canvas.getContext("2d", { alpha: true });
        if (!ctx) throw new Error("Coffee text needs a 2D canvas");
        ctx.textAlign = "left";
        ctx.textBaseline = "alphabetic";
        ctx.fontKerning = "normal";
        ctx.fillStyle = "#fff";
        return ctx;
    }

    function allocate(w, pixels) {
        const height = Math.ceil(pixels / 4) * 4;
        for (const page of pages) {
            const place = pack(page, w, height);
            if (place) return place;
        }
        const size = Math.max(w, height) <= PAGE ? PAGE : LARGE_PAGE;
        const page = { ctx: surface(size), rows: [], version: 0, dirty: null };
        pages.add(page);
        return pack(page, w, height);
    }

    function configure(ctx, font, tracking) {
        ctx.font = font;
        if ("letterSpacing" in ctx) ctx.letterSpacing = `${tracking}px`;
    }

    function shape(ptr, len, fptr, flen, tracking) {
        const text = h.str(ptr, len);
        const font = h.str(fptr, flen);
        const ctx = probe ??= surface(1);
        configure(ctx, font, tracking);
        const m = ctx.measureText(text);
        const tail = text.length && "letterSpacing" in ctx ? tracking : 0;
        const width = Math.max(0, m.width - tail);
        let ascent = m.fontBoundingBoxAscent ?? m.emHeightAscent;
        let descent = m.fontBoundingBoxDescent ?? m.emHeightDescent;
        if (!(ascent + descent > 0)) {
            const em = parseFloat(ctx.font.match(/[\d.]+px/)?.[0]) || 10;
            ascent = em * 0.9;
            descent = em * 0.25;
        }
        return { text, font, m, width, ascent, descent };
    }

    function measure(ptr, len, fptr, flen, tracking, out) {
        const { width, ascent, descent } = shape(ptr, len, fptr, flen, tracking);
        h.floats(out, 4).set([width, ascent, descent, ascent + descent]);
    }

    function run(ptr, len, fptr, flen, tracking, scale) {
        if (runs.size === MAX_ID) throw new Error("Too many live Coffee text runs");
        do {
            nextId = nextId % MAX_ID + 1;
        } while (runs.has(nextId));

        if (!(scale > 0)) scale = 1;
        const { text, font, m, width, ascent, descent } = shape(ptr, len, fptr, flen, tracking);
        const horizontal = span(-Math.max(0, m.actualBoundingBoxLeft ?? 0),
            Math.max(width, m.actualBoundingBoxRight ?? 0), scale);
        const vertical = span(-Math.max(ascent, m.actualBoundingBoxAscent ?? 0),
            Math.max(descent, m.actualBoundingBoxDescent ?? 0), scale);
        const w = horizontal.pixels, height = vertical.pixels;
        const { page, row, slot } = allocate(w, height);
        const x = slot.start, y = row.start;
        const ctx = page.ctx;
        ctx.save();
        ctx.clearRect(x, y, w, height);
        ctx.beginPath();
        ctx.rect(x + 1, y + 1, w - 2, height - 2);
        ctx.clip();
        ctx.setTransform(horizontal.ratio, 0, 0, vertical.ratio,
            x - horizontal.start, y - vertical.start);
        configure(ctx, font, tracking);
        ctx.fillText(text, 0, 0);
        ctx.restore();
        page.version++;
        const dirty = page.dirty;
        if (dirty) {
            const left = Math.min(dirty.x, x), top = Math.min(dirty.y, y);
            dirty.w = Math.max(dirty.x + dirty.w, x + w) - left;
            dirty.h = Math.max(dirty.y + dirty.h, y + height) - top;
            dirty.x = left;
            dirty.y = top;
        } else {
            page.dirty = { x, y, w, h: height };
        }

        const entry = {
            source: ctx.canvas, x, y, w, h: height,
            left: horizontal.start / horizontal.ratio,
            top: vertical.start / vertical.ratio,
            width: w / horizontal.ratio,
            height: height / vertical.ratio,
            get version() { return page.version; },
            consumeDirty() {
                const rect = page.dirty;
                page.dirty = null;
                return rect;
            },
        };
        runs.set(nextId, { entry, page, row, slot });
        return nextId;
    }

    function dropRun(id) {
        const run = runs.get(id);
        if (!run) return;
        runs.delete(id);
        const { page, row, slot } = run;
        row.slots.splice(row.slots.indexOf(slot), 1);
        row.free += slot.length;
        if (!row.slots.length) page.rows.splice(page.rows.indexOf(row), 1);
        if (!page.rows.length && (pages.size > 1 || page.ctx.canvas.width > PAGE)) {
            pages.delete(page);
            page.ctx.canvas.width = 0;
        }
    }

    function clear() {
        runs.clear();
        for (const page of pages) page.ctx.canvas.width = 0;
        pages.clear();
        probe = null;
    }

    Object.assign(h.imports, { measure, run, drop_run: dropRun });
    h.signal.addEventListener("abort", clear, { once: true });
    return { get: id => runs.get(id)?.entry, clear };
}
