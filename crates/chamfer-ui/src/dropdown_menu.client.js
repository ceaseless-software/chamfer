class ChMenu extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-menu-trigger]');
    const menu = this.querySelector('[data-menu-content]');
    if (!trigger || !menu) return;

    const C = window.__ch;
    const sel = '[role="menuitem"],[role="menuitemcheckbox"]';
    const isOpen = () => this.dataset.state === 'open';
    const all = () => Array.from(menu.querySelectorAll(sel));
    const enabled = () => all().filter((el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true');
    const clearHl = () => all().forEach((el) => el.removeAttribute('data-highlighted'));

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

    const opts = { side: 'bottom', align: 'start', offset: 6 };
    const pos = () => C.float.position(this, trigger, menu, opts);

    const setOpen = (open, focusIdx, restoreFocus) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      menu.dataset.state = s;
      if (open) {
        C.float.show(this, trigger, menu, opts);
        C.layers.push({ el: menu, branch: this, closeOnEsc: true, closeOnOutside: true, onDismiss: (r) => setOpen(false, null, r === 'escape') });
        if (focusIdx !== null) {
          const items = enabled();
          if (items.length) highlight(items[focusIdx < 0 ? items.length - 1 : focusIdx], true);
        }
        return;
      }
      C.layers.pop(menu);
      clearHl();
      C.hide(menu, 400);
      if (restoreFocus) trigger.focus();
    };

    let ta = '', taT = null;

    trigger.addEventListener('click', (e) => { e.stopPropagation(); setOpen(!isOpen(), null, false); }, { signal: ac.signal });
    trigger.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') { e.preventDefault(); setOpen(true, 0, false); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); setOpen(true, -1, false); }
    }, { signal: ac.signal });

    menu.addEventListener('pointermove', (e) => {
      const el = e.target instanceof Element ? e.target.closest(sel) : null;
      if (el && !el.hasAttribute('data-disabled')) highlight(el, false);
    }, { signal: ac.signal });
    menu.addEventListener('pointerleave', clearHl, { signal: ac.signal });

    menu.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target.closest(sel) : null;
      if (!el) return;
      if (el.hasAttribute('data-disabled')) { e.preventDefault(); return; }
      if (el.getAttribute('role') === 'menuitemcheckbox') {
        const next = el.getAttribute('aria-checked') !== 'true';
        el.setAttribute('aria-checked', next ? 'true' : 'false');
        el.dataset.state = next ? 'checked' : 'unchecked';
        el.dispatchEvent(new Event('change', { bubbles: true }));
        if (el.dataset.closeOnSelect === 'true') setOpen(false, null, true);
        return;
      }
      setOpen(false, null, true);
    }, { signal: ac.signal });

    menu.addEventListener('keydown', (e) => {
      const items = enabled();
      if (!items.length) return;
      const cur = items.find((x) => x === document.activeElement || x.hasAttribute('data-highlighted')) || null;
      const next = C.roving(items, cur, e.key, { vertical: true });
      if (next) { e.preventDefault(); highlight(next, true); return; }
      if (e.key === 'Tab') { setOpen(false, null, false); return; }
      if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        ta += e.key.toLowerCase();
        if (taT) clearTimeout(taT);
        taT = setTimeout(() => { ta = ''; }, 500);
        const m = items.find((el) => el.textContent.trim().toLowerCase().startsWith(ta));
        if (m) highlight(m, true);
      }
    }, { signal: ac.signal });

    C.float.watch(isOpen, pos, ac.signal);
    ac.signal.addEventListener('abort', () => { if (taT) clearTimeout(taT); C.layers.pop(menu); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-menu')) customElements.define('ch-menu', ChMenu);
