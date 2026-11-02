export function bindAccessibility(h) {
    const { canvas, signal } = h;
    const doc = canvas.ownerDocument;
    const view = doc.defaultView;
    const root = doc.createElement('div');
    root.style.cssText = 'position:fixed;pointer-events:none;overflow:clip;user-select:none;color:transparent;font-size:0';
    canvas.after(root);
    const elements = new Map();
    const fields = [];
    let editor, hidden;

    function matchEditor() {
        const match = editor && fields.findLast(({ last: r }) =>
            editor.x >= r.x && editor.x < r.x + r.w && editor.y >= r.y && editor.y < r.y + r.h);
        if (editor) attribute(editor.element, 'aria-label', match?.last.label);
        if (match === hidden) return;
        if (hidden) describe(hidden.el, hidden.last, false);
        if (match) describe(match.el, match.last, true);
        hidden = match;
    }
    h.syncEditorAccessibility = (element, x, y, w, height) => {
        if (editor && editor.element !== element) editor.element.removeAttribute('aria-label');
        editor = element && { element, x: x + w / 2, y: y + height / 2 };
        matchEditor();
    };

    function align() {
        const { left, top, width, height } = canvas.getBoundingClientRect();
        root.style.left = `${left}px`;
        root.style.top = `${top}px`;
        root.style.width = `${width}px`;
        root.style.height = `${height}px`;
    }
    const observer = new view.ResizeObserver(align);
    observer.observe(canvas);
    view.addEventListener('scroll', align, { capture: true, passive: true, signal });
    view.addEventListener('resize', align, { signal });
    align();

    function activate(event) {
        const el = event.target;
        if (el.parentNode !== root || el.tabIndex !== 0) return;
        if (event.type === 'keydown' && event.key !== 'Enter' && event.key !== ' ') return;
        event.preventDefault();
        event.stopPropagation();
        if (event.repeat) return;
        const id = BigInt(el.dataset.coffeeId);
        h.api.coffee_action(Number(id & 0xffffffffn), Number(id >> 32n));
    }
    root.addEventListener('click', activate, { signal });
    root.addEventListener('keydown', activate, { signal });

    h.imports.semantics = (ptr, len) => {
        const records = JSON.parse(h.str(ptr, len));
        const live = new Set(records.map(r => r.id));
        for (const [id, entry] of elements) {
            if (!live.has(id)) {
                entry.el.remove();
                elements.delete(id);
            }
        }
        fields.length = 0;
        let cursor = root.firstElementChild;
        for (const r of records) {
            let entry = elements.get(r.id);
            if (!entry) {
                const el = doc.createElement('div');
                el.style.cssText = 'position:absolute;pointer-events:none;overflow:clip';
                el.dataset.coffeeId = r.id;
                entry = { el };
                elements.set(r.id, entry);
            }
            const { el, last } = entry;
            if (last?.x !== r.x) el.style.left = `${r.x}px`;
            if (last?.y !== r.y) el.style.top = `${r.y}px`;
            if (last?.w !== r.w) el.style.width = `${r.w}px`;
            if (last?.h !== r.h) el.style.height = `${r.h}px`;
            if (last?.axId !== r.axId) el.dataset.axId = r.axId;
            if (last?.label !== r.label) el.setAttribute('aria-label', r.label);
            if (last?.role !== r.role || last?.value !== r.value || last?.selected !== r.selected ||
                last?.pressable !== r.pressable || last?.label !== r.label) {
                describe(el, r, entry === hidden);
            }
            entry.last = r;
            if (isField(r.role)) fields.push(entry);
            if (el !== cursor) {
                if (el.parentNode === root && root.moveBefore) root.moveBefore(el, cursor);
                else root.insertBefore(el, cursor);
            }
            cursor = el.nextElementSibling;
        }
        matchEditor();
    };

    signal.addEventListener('abort', () => {
        observer.disconnect();
        h.syncEditorAccessibility(null);
        delete h.syncEditorAccessibility;
        fields.length = 0;
        elements.clear();
        root.remove();
    }, { once: true });
}

function attribute(el, name, value) {
    if (value == null) el.removeAttribute(name);
    else if (el.getAttribute(name) !== String(value)) el.setAttribute(name, value);
}

function isField(role) {
    return role === 'textbox' || role === 'searchbox';
}

function describe(el, { role, value, label, selected, pressable }, editing) {
    const field = isField(role);
    const check = role === 'checkbox' || role === 'radio';
    const range = ['slider', 'spinbutton', 'scrollbar', 'progressbar'].includes(role);
    attribute(el, 'role', role);
    attribute(el, 'aria-hidden', editing ? true : null);
    attribute(el, 'tabindex', editing ? -1 : pressable || field ? 0 : null);
    attribute(el, 'data-value', value);
    attribute(el, 'aria-selected', role !== 'button' && !check ? selected : null);
    attribute(el, 'aria-pressed', role === 'button' ? selected : null);
    attribute(el, 'aria-checked', check ? (value == null ? !!selected : value === 'true' || Number(value) === 1) : null);
    attribute(el, 'aria-valuenow', range && value && Number.isFinite(Number(value)) ? value : null);
    attribute(el, 'aria-valuetext', range ? value : null);
    const text = field ? value ?? '' : role === 'paragraph' ? label : '';
    if (el.textContent !== text) el.textContent = text;
}
