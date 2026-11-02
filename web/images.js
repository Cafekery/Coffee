function surface(width, height) {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Coffee could not allocate a 2D image canvas");
    return ctx;
}

function pixels(width, height, bgra) {
    if (width <= 0 || height <= 0 || bgra.length !== width * height * 4) {
        throw new RangeError("Coffee image needs width × height × 4 bytes of BGRA");
    }
    const ctx = surface(width, height);
    const image = ctx.createImageData(width, height);
    const rgba = image.data;
    for (let i = 0; i < bgra.length; i += 4) {
        const a = bgra[i + 3];
        if (!a) continue;
        const scale = 255 / a;
        rgba[i] = bgra[i + 2] * scale;
        rgba[i + 1] = bgra[i + 1] * scale;
        rgba[i + 2] = bgra[i] * scale;
        rgba[i + 3] = a;
    }
    ctx.putImageData(image, 0, 0);
    return ctx.canvas;
}

async function decode(input, signal) {
    let blob = input;
    if (typeof input === "string") {
        const response = await fetch(input, { signal });
        if (!response.ok) throw new Error(`Image fetch failed: HTTP ${response.status}`);
        blob = await response.blob();
    }
    signal.throwIfAborted();
    if (typeof createImageBitmap === "function" && !blob.type.startsWith("image/svg+xml")) {
        try {
            return await createImageBitmap(blob, { premultiplyAlpha: "none" });
        } catch {
            signal.throwIfAborted();
        }
    }

    if (/^\s*</.test(await blob.slice(0, 1024).text())) {
        blob = blob.slice(0, blob.size, "image/svg+xml");
    }
    signal.throwIfAborted();
    const image = new Image();
    const url = URL.createObjectURL(blob);
    const release = () => {
        image.removeAttribute("src");
        URL.revokeObjectURL(url);
    };
    signal.addEventListener("abort", release, { once: true });
    try {
        image.src = url;
        await image.decode();
        signal.throwIfAborted();
        const { naturalWidth: width, naturalHeight: height } = image;
        if (!width || !height) throw new Error("Empty image");
        const ctx = surface(width, height);
        ctx.drawImage(image, 0, 0, width, height);
        return ctx.canvas;
    } finally {
        signal.removeEventListener("abort", release);
        if (!signal.aborted) release();
    }
}

function dispose(source) {
    if (source.close) source.close();
    else source.width = 0;
}

const FIRST_MASK = 1 << 23;
const MAX_MASK_BYTES = 64 * 1024;
const MAX_DROPPED_MASKS = 32;

function sameBytes(a, b) {
    if (a.length !== b.length) return false;
    for (let i = 0; i < a.length; i++) {
        if (a[i] !== b[i]) return false;
    }
    return true;
}

export function makeImages(h) {
    const ready = new Map();
    const pending = new Map();
    const droppedMasks = new Map();
    let version = 0;

    function drop(id) {
        const job = pending.get(id);
        if (job) {
            pending.delete(id);
            job.abort();
        }
        const image = ready.get(id);
        if (image) {
            ready.delete(id);
            if (image.mask) {
                droppedMasks.set(id, image);
                if (droppedMasks.size > MAX_DROPPED_MASKS) {
                    const oldest = droppedMasks.keys().next().value;
                    dispose(droppedMasks.get(oldest).source);
                    droppedMasks.delete(oldest);
                }
            } else {
                dispose(image.source);
            }
        }
    }

    function clear() {
        for (const id of pending.keys()) drop(id);
        for (const id of ready.keys()) drop(id);
        for (const image of droppedMasks.values()) dispose(image.source);
        droppedMasks.clear();
    }

    h.imports.image = (id, kind, width, height, ptr, len) => {
        if (h.signal.aborted) return;
        drop(id);
        if (kind === 0) {
            const bgra = h.bytes(ptr, len);
            const old = droppedMasks.get(id);
            if (old) {
                droppedMasks.delete(id);
                if (old.source.width === width && old.source.height === height && sameBytes(old.mask, bgra)) {
                    ready.set(id, old);
                    return;
                }
                dispose(old.source);
            }
            const source = pixels(width, height, bgra);
            const mask = id >= FIRST_MASK && bgra.length <= MAX_MASK_BYTES ? new Uint8Array(bgra) : null;
            ready.set(id, { source, version: ++version, mask });
            return;
        }

        if (kind !== 1 && kind !== 2) throw new RangeError(`Unknown Coffee image kind ${kind}`);
        const input = kind === 1 ? new Blob([h.bytes(ptr, len)]) : h.str(ptr, len);
        const job = new AbortController();
        pending.set(id, job);
        function finish(source) {
            if (pending.get(id) !== job) {
                if (source) dispose(source);
                return;
            }
            pending.delete(id);
            if (source) ready.set(id, { source, version: ++version });
            h.api.coffee_image(id, source?.width ?? 0, source?.height ?? 0);
        }
        decode(input, job.signal).then(finish, () => finish(null));
    };
    h.imports.drop_image = drop;
    h.signal.addEventListener("abort", clear, { once: true });
    return { get: id => ready.get(id), clear };
}
