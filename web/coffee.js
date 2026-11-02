import { makeImages } from './images.js';
import { makeText } from './text.js';
import { makeRenderer } from './renderer.js';
import { bindInput } from './input.js';
import { bindAccessibility } from './accessibility.js';

async function load(url, h) {
    const response = await fetch(url, { signal: h.signal });
    if (!response.ok) throw new Error(`Could not load ${url}: HTTP ${response.status} ${response.statusText}`);

    const coffee = { ...h.imports };
    for (const name of ['edit', 'clipboard', 'segment', 'semantics']) {
        coffee[name] = (...args) => h.imports[name](...args);
    }

    const mime = response.headers.get('Content-Type')?.trim().toLowerCase();
    const { module, instance } = WebAssembly.instantiateStreaming && mime === 'application/wasm'
        ? await WebAssembly.instantiateStreaming(response, { coffee })
        : await WebAssembly.instantiate(await response.arrayBuffer(), { coffee });

    const [line] = WebAssembly.Module.customSections(module, 'coffee');
    if (line && !document.querySelector('meta[name="generator"][content^="Made with Coffee"]')) {
        const meta = document.createElement('meta');
        meta.name = 'generator';
        meta.content = new TextDecoder().decode(line);
        document.head.append(meta);
    }
    return instance.exports;
}

export async function mount(canvas, url) {
    const gl = canvas.getContext('webgl2', {
        alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false,
    });
    if (!gl) throw new Error('Coffee needs WebGL 2. Enable hardware acceleration or use a browser with WebGL 2 support.');

    const controller = new AbortController();
    const { signal } = controller;
    const encoder = new TextEncoder();
    const decoder = new TextDecoder('utf-8', { ignoreBOM: true });
    const stats = { frames: 0, draws: 0, instances: 0, lastMs: 0 };
    const h = {
        canvas, gl, signal, stats, invalidate, api: null, imports: {},
        bytes(ptr, len) { return new Uint8Array(h.api.memory.buffer, ptr >>> 0, len >>> 0); },
        floats(ptr, len) { return new Float32Array(h.api.memory.buffer, ptr >>> 0, len >>> 0); },
        str(ptr, len) { return decoder.decode(h.bytes(ptr, len)); },
        send(string) {
            const data = encoder.encode(string);
            const ptr = h.api.coffee_buffer(data.length);
            h.bytes(ptr, data.length).set(data);
            return data.length;
        },
    };

    const timers = new Map();
    function cancel(token) {
        clearTimeout(timers.get(token));
        timers.delete(token);
    }
    function schedule(token, delay) {
        if (signal.aborted) return;
        cancel(token);
        const deadline = performance.now() + delay;
        function fire() {
            const left = deadline - performance.now();
            if (left > 0) return arm(left);
            timers.delete(token);
            h.api.coffee_timer(token);
        }
        function arm(ms) {
            timers.set(token, setTimeout(fire, Math.min(0x7fffffff, Math.ceil(ms))));
        }
        arm(delay);
    }

    const oldTitle = document.title;
    const oldCursor = canvas.style.cursor;
    Object.assign(h.imports, {
        now: () => performance.now() / 1000,
        request_frame: invalidate, schedule, cancel,
        title(ptr, len) { document.title = h.str(ptr, len); },
        cursor(ptr, len) { canvas.style.cursor = h.str(ptr, len); },
        report(ptr, len) { console.error('[Coffee]', h.str(ptr, len)); },
    });

    let renderer, observer, resolution;
    let width = 0, height = 0, scale = 0;
    let raf = null, lost = false, resized = false, fontsChanged = false;
    function pause() {
        if (raf !== null) cancelAnimationFrame(raf);
        raf = null;
    }
    function invalidate() {
        if (raf === null && width && height && !lost && !document.hidden && !signal.aborted) {
            raf = requestAnimationFrame(frame);
        }
    }
    function frame() {
        try {
            if (resized) resize();
            if (fontsChanged) {
                fontsChanged = false;
                h.text.clear();
                h.api.coffee_fonts();
            }
            raf = null;
            const start = performance.now();
            h.api.coffee_frame(start / 1000);
            stats.lastMs = performance.now() - start;
            stats.frames++;
        } catch (error) {
            destroy();
            throw error;
        }
    }

    function measure() {
        const box = canvas.getBoundingClientRect();
        const dpr = window.devicePixelRatio || 1;
        if (width === box.width && height === box.height && scale === dpr) return;
        if (scale !== dpr) {
            resolution?.removeEventListener('change', measure);
            resolution = window.matchMedia(`(resolution: ${dpr}dppx)`);
            resolution.addEventListener('change', measure, { signal });
        }
        width = box.width;
        height = box.height;
        scale = dpr;
        resized = true;
        if (width && height) invalidate();
        else pause();
    }
    function resize() {
        resized = false;
        const pixelsWide = Math.max(1, Math.round(width * scale));
        const pixelsHigh = Math.max(1, Math.round(height * scale));
        if (canvas.width !== pixelsWide) canvas.width = pixelsWide;
        if (canvas.height !== pixelsHigh) canvas.height = pixelsHigh;
        h.api.coffee_resize(width, height, scale);
    }
    function fonts() {
        fontsChanged = true;
        invalidate();
    }
    function destroy() {
        if (signal.aborted) return;
        controller.abort();
        pause();
        observer?.disconnect();
        for (const timer of timers.values()) clearTimeout(timer);
        timers.clear();
        renderer?.destroy();
        h.images?.clear();
        h.text?.clear();
        canvas.style.cursor = oldCursor;
        document.title = oldTitle;
    }

    try {
        h.images = makeImages(h);
        h.text = makeText(h);
        renderer = makeRenderer(h);
        canvas.addEventListener('webglcontextlost', event => {
            event.preventDefault();
            lost = true;
            pause();
        }, { signal });
        canvas.addEventListener('webglcontextrestored', () => {
            renderer.reset();
            lost = false;
            h.api?.coffee_reset();
            invalidate();
        }, { signal });

        h.api = await load(url, h);
        h.input = bindInput(h);
        bindAccessibility(h);
        h.api.coffee_start();
        measure();
        resize();

        observer = new ResizeObserver(measure);
        observer.observe(canvas);
        window.addEventListener('resize', measure, { signal });
        document.addEventListener('visibilitychange', () => {
            if (document.hidden) return pause();
            measure();
            invalidate();
        }, { signal });
        document.fonts.addEventListener('loadingdone', fonts, { signal });
        if (document.fonts.status === 'loading') document.fonts.ready.then(fonts);
        return { canvas, api: h.api, destroy, stats };
    } catch (error) {
        destroy();
        throw error;
    }
}
