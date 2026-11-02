const MOVE = 0, DOWN = 1, UP = 2, EXIT = 3, CANCEL = 4;
const TOUCH_SLOP = 5;

export function bindInput(h) {
    const { canvas, signal } = h;
    const doc = canvas.ownerDocument;
    const win = doc.defaultView;
    const apple = /Mac|iPhone|iPad|iPod|iOS/.test(win.navigator.userAgentData?.platform || win.navigator.platform);
    const on = (target, name, fn, options) => target.addEventListener(name, fn, { signal, ...options });
    const original = { touchAction: canvas.style.touchAction, userSelect: canvas.style.userSelect };
    const hadTabIndex = canvas.hasAttribute('tabindex');
    if (!hadTabIndex) canvas.tabIndex = 0;
    canvas.style.touchAction = 'none';
    canvas.style.userSelect = 'none';

    const editor = bindEditor(h, doc, on);
    const held = new Map();
    function mods(e) {
        return (e.metaKey || (!apple && e.ctrlKey) ? 1 : 0) | (e.shiftKey ? 2 : 0) |
            (e.altKey ? 4 : 0) | (e.ctrlKey ? 8 : 0);
    }
    function key(e) {
        if (!h.api || e.isComposing || e.keyCode === 229 || editor.composing) return;
        const down = e.type === 'keydown';
        const code = e.code || e.key.toLowerCase();
        let base = held.get(code);
        if (down) {
            if (e.defaultPrevented || ![canvas, editor.element, doc.body, doc, win].includes(e.target)) return;
            base = keyName(e);
            if (!base || (e.target === editor.element && nativeEdit(e, base))) return;
            held.set(code, base);
        } else {
            if (!base) return;
            held.delete(code);
        }
        if (h.api.coffee_key(+down, +e.repeat, mods(e), h.send(base))) e.preventDefault();
    }
    on(win, 'keydown', key);
    on(win, 'keyup', key);

    const pointers = new Map();
    let press, lastClick, pinchDistance, momentum;
    function point(e, rect = canvas.getBoundingClientRect()) {
        return { x: e.clientX - rect.left, y: e.clientY - rect.top, time: e.timeStamp };
    }
    function pointer(kind, p, m, button = 0, clicks = 0) {
        h.api.coffee_pointer(kind, p.x, p.y, button, clicks, m);
    }
    function release(id) {
        pointers.delete(id);
        if (canvas.hasPointerCapture(id)) canvas.releasePointerCapture(id);
    }
    function cancelPress(p, m) {
        if (press && !press.scrolling) {
            pointer(CANCEL, p, m, press.button);
            pointer(EXIT, p, m);
        }
        lastClick = undefined;
    }
    function pinch(phase) {
        const [a, b] = pointers.values();
        const distance = Math.hypot(a.x - b.x, a.y - b.y);
        const delta = phase === 1 && pinchDistance > 0 ? distance / pinchDistance - 1 : 0;
        pinchDistance = distance;
        h.api.coffee_pinch((a.x + b.x) / 2, (a.y + b.y) / 2, delta, phase);
    }
    on(canvas, 'pointerdown', e => {
        if (!h.api || e.button > 2 || pointers.has(e.pointerId)) return;
        const touch = e.pointerType === 'touch';
        if (pointers.size && (!touch || pointers.size === 2 || (press && !press.touch))) return;
        e.preventDefault();
        stopMomentum();
        const p = point(e), m = mods(e);
        pointers.set(e.pointerId, p);
        try { canvas.setPointerCapture(e.pointerId); } catch (err) {
            if (err.name !== 'NotFoundError') throw err;
        }
        if (pointers.size === 2) {
            cancelPress(press?.last, m);
            press = undefined;
            pinch(0);
            return;
        }
        const again = lastClick && lastClick.type === e.pointerType && lastClick.button === e.button &&
            p.time - lastClick.time <= (touch ? 350 : 500) &&
            Math.hypot(p.x - lastClick.x, p.y - lastClick.y) <= (touch ? 24 : 5);
        const clicks = e.detail || (again ? lastClick.clicks + 1 : 1);
        const drag = touch && h.api.coffee_drag_at(p.x, p.y);
        press = { start: p, last: p, button: e.button, clicks, touch, drag, samples: [p] };
        if (!editor.element) canvas.focus({ preventScroll: true });
        pointer(DOWN, p, m, e.button, clicks);
        if (editor.element && doc.activeElement !== editor.element) editor.focusAt(p.x, p.y);
    });

    function moveTouch(p, m) {
        const { start, last, samples } = press;
        press.last = p;
        if (press.drag) {
            pointer(MOVE, p, m);
            return;
        }
        samples.push(p);
        if (samples.length > 16) samples.shift();
        let dx = last.x - p.x, dy = last.y - p.y;
        if (!press.scrolling) {
            dx = start.x - p.x;
            dy = start.y - p.y;
            const distance = Math.hypot(dx, dy);
            if (distance <= TOUCH_SLOP) return;
            cancelPress(p, m);
            press.scrolling = true;
            press.vertical = Math.abs(dy) > 1.5 * Math.abs(dx);
            press.horizontal = Math.abs(dx) > 1.5 * Math.abs(dy);
            dx *= 1 - TOUCH_SLOP / distance;
            dy *= 1 - TOUCH_SLOP / distance;
        }
        scroll(press, dx, dy, m);
    }
    function scroll(s, dx, dy, m) {
        if (s.vertical) dx = 0;
        if (s.horizontal) dy = 0;
        if (dx || dy) h.api.coffee_wheel(s.start.x, s.start.y, dx, dy, m);
    }
    function stopMomentum() {
        if (momentum !== undefined) win.cancelAnimationFrame(momentum);
        momentum = undefined;
    }
    function coast(s, lift, m) {
        const end = s.last;
        if (lift - end.time > 45) return;
        let first = end;
        for (let i = s.samples.length - 2; i >= 0; --i) {
            const sample = s.samples[i];
            if (end.time - sample.time > (first === end ? 80 : 35)) break;
            if (sample.time < end.time) first = sample;
        }
        const dt = end.time - first.time;
        if (dt <= 0) return;
        const vx = s.vertical ? 0 : (first.x - end.x) / dt;
        const vy = s.horizontal ? 0 : (first.y - end.y) / dt;
        const speed = Math.hypot(vx, vy);
        if (speed < 0.045) return;
        let gain = Math.min(1, 4 / speed);
        const start = win.performance.now();
        let last = start;
        function step(now) {
            momentum = undefined;
            if (signal.aborted || now - start > 3000 || speed * gain < 0.01) return;
            const elapsed = Math.max(0, Math.min(50, now - last));
            last = now;
            const decay = 0.998 ** elapsed;
            const distance = gain * (decay - 1) / Math.log(0.998);
            gain *= decay;
            scroll(s, vx * distance, vy * distance, m);
            momentum = win.requestAnimationFrame(step);
        }
        momentum = win.requestAnimationFrame(step);
    }
    on(canvas, 'pointermove', e => {
        if (!h.api) return;
        const p = point(e);
        if (pointers.has(e.pointerId)) {
            pointers.set(e.pointerId, p);
            if (pointers.size === 2) return pinch(1);
            if (!press) return;
            if (press.touch) return moveTouch(p, mods(e));
            press.last = p;
        } else if (pointers.size || e.pointerType === 'touch') return;
        pointer(MOVE, p, mods(e), press?.button);
    });
    function finish(e) {
        if (!pointers.has(e.pointerId)) return;
        const cancelled = e.type !== 'pointerup';
        const p = cancelled ? pointers.get(e.pointerId) : point(e);
        const m = mods(e);
        if (pointers.size === 2) pinch(2);
        release(e.pointerId);
        if (!press) return;
        if (cancelled) {
            cancelPress(p, m);
        } else {
            if (press.touch && (p.x !== press.last.x || p.y !== press.last.y)) moveTouch(p, m);
            if (press.scrolling) {
                coast(press, p.time, m);
            } else {
                const { button, clicks, start } = press;
                lastClick = Math.hypot(p.x - start.x, p.y - start.y) <= TOUCH_SLOP
                    ? { ...p, button, clicks, type: e.pointerType } : undefined;
                pointer(UP, p, m, button, clicks);
                if (press.touch) pointer(EXIT, p, m);
            }
        }
        press = undefined;
    }
    on(canvas, 'pointerup', finish);
    on(canvas, 'pointercancel', finish);
    on(canvas, 'lostpointercapture', finish);
    on(canvas, 'pointerleave', e => {
        if (h.api && !pointers.size && e.pointerType !== 'touch') pointer(EXIT, point(e), mods(e));
    });
    on(canvas, 'contextmenu', e => e.preventDefault());
    on(canvas, 'wheel', e => {
        if (!h.api) return;
        e.preventDefault();
        stopMomentum();
        const rect = canvas.getBoundingClientRect();
        const p = point(e, rect);
        const mode = e.deltaMode;
        const line = mode === 1 ? parseFloat(win.getComputedStyle(canvas).lineHeight) || 16 : 1;
        const dx = e.deltaX * (mode === 2 ? rect.width : line);
        const dy = e.deltaY * (mode === 2 ? rect.height : line);
        h.api.coffee_wheel(p.x, p.y, dx, dy, mods(e));
    }, { passive: false });

    let active;
    function focus(next) {
        queueMicrotask(() => {
            if (!h.api || signal.aborted || active === next) return;
            active = next;
            if (!active) {
                stopMomentum();
                held.clear();
                if (pointers.size === 2) pinch(2);
                cancelPress(press?.last, 0);
                press = undefined;
                for (const id of pointers.keys()) release(id);
            }
            h.api.coffee_focus(+active);
        });
    }
    on(win, 'blur', () => focus(false));
    on(win, 'focus', () => focus(!doc.hidden));
    on(doc, 'visibilitychange', () => focus(!doc.hidden && doc.hasFocus()));
    signal.addEventListener('abort', () => {
        stopMomentum();
        for (const id of pointers.keys()) release(id);
        Object.assign(canvas.style, original);
        if (!hadTabIndex) canvas.removeAttribute('tabindex');
    }, { once: true });
    return editor;
}

function keyName(e) {
    const key = e.key.toLowerCase();
    if (key === ' ' || key === 'spacebar') return 'space';
    if (/^arrow(left|right|up|down)$/.test(key)) return key.slice(5);
    if (/^(enter|tab|backspace|delete|escape|home|end|pageup|pagedown|f([1-9]|1[0-2]))$/.test(key)) return key;
    if ([...e.key].length !== 1) return '';
    if (/^Key[A-Z]$/.test(e.code) && !/\p{Script=Latin}/u.test(key)) return e.code[3].toLowerCase();
    if (e.shiftKey && /^Digit\d$/.test(e.code)) return e.code[5];
    if (e.shiftKey) {
        const plain = { Minus: '-', Equal: '=', BracketLeft: '[', BracketRight: ']', Backslash: '\\',
            Semicolon: ';', Quote: "'", Comma: ',', Period: '.', Slash: '/', Backquote: '`' };
        if (plain[e.code]) return plain[e.code];
    }
    return key;
}

function nativeEdit(e, key) {
    if (key === 'escape' || key === 'tab') return false;
    if (['left', 'right', 'home', 'end', 'backspace', 'delete'].includes(key)) return true;
    if (['enter', 'up', 'down', 'pageup', 'pagedown'].includes(key)) return e.target.localName === 'textarea';
    if (e.metaKey || e.ctrlKey) return e.getModifierState('AltGraph') || ['a', 'c', 'x', 'v', 'z', 'y'].includes(key);
    return key === 'space' || [...key].length === 1;
}

function bindEditor(h, doc, on) {
    const win = doc.defaultView;
    let field;
    function close() {
        const old = field;
        field = undefined;
        if (!old) return;
        old.element.blur();
        h.syncEditorAccessibility(null);
        old.element.remove();
    }
    function position() {
        if (!field) return;
        const rect = h.canvas.getBoundingClientRect();
        field.element.style.left = `${rect.left + field.x}px`;
        field.element.style.top = `${rect.top + field.y}px`;
    }
    on(win, 'scroll', position, { capture: true, passive: true });
    on(win, 'resize', position);
    h.signal.addEventListener('abort', close, { once: true });

    function snapshot(f) {
        const el = f.element;
        return [el.value, el.selectionStart, el.selectionEnd, +(el.selectionDirection === 'backward'), +f.composing];
    }
    function changed(e) {
        const f = field;
        if (!f || f.writing || (e.target !== f.element && (e.target !== doc || doc.activeElement !== f.element))) return;
        if (e.type === 'compositionstart' || e.isComposing) f.composing = true;
        if (e.type === 'compositionend') f.composing = false;
        if (f.pending) return;
        f.pending = true;
        queueMicrotask(() => {
            f.pending = false;
            if (h.signal.aborted || f !== field || !h.api) return;
            const next = snapshot(f);
            if (next.every((v, i) => v === f.last[i])) return;
            f.last = next;
            const [value, start, end, backward, composing] = next;
            h.api.coffee_edit(h.send(value), start, end, backward, composing);
        });
    }
    for (const type of ['input', 'compositionstart', 'compositionupdate', 'compositionend', 'select', 'selectionchange']) {
        on(doc, type, changed, { capture: true });
    }
    h.imports.edit = (enabled, multiline, ptr, len, start, end, x, y, w, height, fp, fl, color, direction) => {
        if (!enabled || h.signal.aborted) return close();
        const tag = multiline ? 'textarea' : 'input';
        const fresh = field?.element.localName !== tag;
        if (fresh) {
            close();
            const element = doc.createElement(tag);
            element.tabIndex = -1;
            element.autocomplete = 'off';
            element.style.cssText = 'position:fixed;box-sizing:border-box;margin:0;border:0;padding:0;' +
                'resize:none;overflow:hidden;opacity:0;caret-color:transparent;pointer-events:none';
            field = { element, composing: false };
            doc.body.appendChild(element);
        }
        const f = field, el = f.element;
        f.x = x;
        f.y = y;
        position();
        el.style.width = `${Math.max(1, w)}px`;
        el.style.height = `${Math.max(1, height)}px`;
        el.style.font = h.str(fp, fl);
        h.syncEditorAccessibility(el, x, y, w, height);
        if (f.composing || f.pending) return;
        f.writing = true;
        const value = h.str(ptr, len);
        if (el.value !== value) el.value = value;
        if (fresh || doc.activeElement === h.canvas) el.focus({ preventScroll: true });
        const dir = direction ? 'backward' : 'forward';
        if (el.selectionStart !== start || el.selectionEnd !== end || (start !== end && el.selectionDirection !== dir)) {
            el.setSelectionRange(start, end, dir);
        }
        f.last = snapshot(f);
        f.writing = false;
    };
    h.imports.clipboard = (ptr, len) => {
        const value = h.str(ptr, len);
        function fallback() {
            if (h.signal.aborted || !doc.execCommand) return;
            function fill(e) {
                e.clipboardData.setData('text/plain', value);
                e.preventDefault();
            }
            doc.addEventListener('copy', fill, { once: true });
            try { doc.execCommand('copy'); } finally { doc.removeEventListener('copy', fill); }
        }
        const clipboard = win.navigator.clipboard;
        if (clipboard?.writeText) clipboard.writeText(value).catch(fallback);
        else queueMicrotask(fallback);
    };
    const graphemes = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
    const words = new Intl.Segmenter(undefined, { granularity: 'word' });
    h.imports.segment = (ptr, len, offset, mode) => {
        const text = h.str(ptr, len);
        const forward = mode & 1;
        const word = mode >= 2;
        const parts = (word ? words : graphemes).segment(text);
        let at = Math.min(offset >>> 0, text.length);
        while (forward ? at < text.length : at > 0) {
            const part = parts.containing(forward ? at : at - 1);
            at = part.index + (forward ? part.segment.length : 0);
            if (!word || part.isWordLike) break;
        }
        return at;
    };
    return {
        get element() { return field?.element; },
        get composing() { return field?.composing; },
        focusAt(x, y) {
            if (!field || field.composing) return;
            const el = field.element;
            if (x >= field.x && y >= field.y && x < field.x + el.offsetWidth && y < field.y + el.offsetHeight) {
                el.focus({ preventScroll: true });
            }
        },
    };
}
