class ChSelect extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-select-trigger]');
    const list = this.querySelector('[data-select-list]');
    const valueEl = this.querySelector('[data-select-value]');
    const input = this.querySelector('[data-select-input]');
    if (!trigger || !list) return;

    const C = window.__ch;
    const initVal = input ? input.value : '';
    const initLabel = valueEl ? valueEl.textContent : '';
    const opts = { side: 'bottom', align: 'start', offset: 6 };
    const isOpen = () => this.dataset.state === 'open';
    const all = () => Array.from(list.querySelectorAll('[role="option"]'));
    const enabled = () => all().filter((el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true');
    const pos = () => C.float.position(this, trigger, list, opts);

    const highlight = (target, focusIt) => {
      for (const el of all()) {
        if (el === target) {
          el.setAttribute('data-highlighted', '');
          if (focusIt) {
            el.tabIndex = 0;
            el.focus({ preventScroll: true });
            el.scrollIntoView?.({ block: 'nearest' });
          }
        } else {
          el.removeAttribute('data-highlighted');
          if (focusIt) el.tabIndex = -1;
        }
      }
    };

    const setOpen = (open, focusIt, restoreFocus) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      list.dataset.state = s;
      if (open) {
        C.float.show(this, trigger, list, opts);
        C.layers.push({ el: list, branch: this, closeOnEsc: true, closeOnOutside: true, onDismiss: (r) => setOpen(false, false, r === 'escape') });
        const en = enabled();
        const cur = en.find((el) => el.getAttribute('aria-selected') === 'true') || en[0];
        if (cur) highlight(cur, focusIt);
        return;
      }
      C.layers.pop(list);
      all().forEach((el) => el.removeAttribute('data-highlighted'));
      C.hide(list, 400);
      if (restoreFocus) trigger.focus();
    };

    const choose = (opt, close) => {
      if (!opt || opt.hasAttribute('data-disabled')) return;
      const val = opt.dataset.value || '';
      const label = opt.dataset.label || opt.textContent.trim();
      for (const el of all()) {
        const active = el === opt;
        el.setAttribute('aria-selected', active ? 'true' : 'false');
        el.dataset.state = active ? 'checked' : 'unchecked';
      }
      if (valueEl) valueEl.textContent = label;
      if (input && close) {
        input.value = val;
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (close) setOpen(false, false, true);
    };

    let ta = '', taT = null;
    let downAt = 0, dragged = false, skipClick = false;

    trigger.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 || isOpen()) return;
      downAt = Date.now();
      dragged = false;
      skipClick = true;
      setOpen(true, false, false);
    }, { signal: ac.signal });

    trigger.addEventListener('click', (e) => {
      e.stopPropagation();
      if (skipClick) { skipClick = false; return; }
      setOpen(!isOpen(), true, false);
    }, { signal: ac.signal });

    document.addEventListener('pointermove', (e) => {
      if (!downAt || !isOpen()) return;
      dragged = true;
      const el = document.elementFromPoint(e.clientX, e.clientY)?.closest?.('[role="option"]');
      if (el && list.contains(el) && !el.hasAttribute('data-disabled')) highlight(el, false);
    }, { signal: ac.signal });

    document.addEventListener('pointerup', (e) => {
      if (!downAt) return;
      const held = Date.now() - downAt > 180;
      downAt = 0;
      if ((held || dragged) && isOpen()) {
        const el = document.elementFromPoint(e.clientX, e.clientY)?.closest?.('[role="option"]');
        if (el && list.contains(el) && !el.hasAttribute('data-disabled')) choose(el, true);
      }
    }, { signal: ac.signal });

    trigger.addEventListener('keydown', (e) => {
      if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) { e.preventDefault(); setOpen(true, true, false); }
    }, { signal: ac.signal });

    list.addEventListener('click', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt) choose(opt, true);
    }, { signal: ac.signal });

    list.addEventListener('pointermove', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt && !opt.hasAttribute('data-disabled')) highlight(opt, false);
    }, { signal: ac.signal });

    list.addEventListener('keydown', (e) => {
      const en = enabled();
      if (!en.length) return;
      const cur = en.find((x) => x === document.activeElement || x.hasAttribute('data-highlighted')) || null;
      const next = C.roving(en, cur, e.key, { vertical: true });
      if (next) { e.preventDefault(); highlight(next, true); return; }
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); if (cur) choose(cur, true); return; }
      if (e.key === 'Tab') { setOpen(false, false, false); return; }
      if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        ta += e.key.toLowerCase();
        if (taT) clearTimeout(taT);
        taT = setTimeout(() => { ta = ''; }, 500);
        const m = en.find((el) => (el.dataset.label || el.textContent).trim().toLowerCase().startsWith(ta));
        if (m) highlight(m, true);
      }
    }, { signal: ac.signal });

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => {
          const orig = all().find((el) => (el.dataset.value || '') === initVal);
          if (orig) choose(orig, false);
          if (input) input.value = initVal;
          if (valueEl) valueEl.textContent = initLabel;
        }, 0);
      }, { signal: ac.signal });
    }

    C.float.watch(isOpen, pos, ac.signal);
    ac.signal.addEventListener('abort', () => { if (taT) clearTimeout(taT); C.layers.pop(list); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-select')) customElements.define('ch-select', ChSelect);
