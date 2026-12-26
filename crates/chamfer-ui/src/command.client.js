class ChCommand extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.commandId;
    const key = (this.dataset.shortcut || '').toLowerCase();
    const d = this.querySelector('dialog');
    const input = this.querySelector('[data-command-input]');
    const empty = this.querySelector('[data-command-empty]');
    if (!id || !d || !input) return;

    const C = window.__ch;
    let opener = null, downOut = false, locked = false;
    const all = () => Array.from(d.querySelectorAll('[data-command-item]'));
    const visible = () => all().filter((el) => !el.hidden && !el.hasAttribute('data-disabled'));
    const set = (s) => { this.dataset.state = s; d.dataset.state = s; };

    const hl = (el) => {
      for (const o of all()) o.removeAttribute('data-highlighted');
      if (el) { el.setAttribute('data-highlighted', ''); el.scrollIntoView?.({ block: 'nearest' }); }
    };

    const filter = (q) => {
      const nq = q.trim().toLowerCase();
      let total = 0;
      for (const g of d.querySelectorAll('[data-command-group]')) {
        let count = 0;
        for (const el of g.querySelectorAll('[data-command-item]')) {
          const ok = !nq || (el.dataset.label || el.textContent).toLowerCase().includes(nq);
          el.hidden = !ok;
          if (ok) { count++; total++; }
        }
        g.hidden = count === 0;
      }
      if (empty) empty.hidden = total > 0;
      hl(visible()[0] || null);
    };

    const open = (trig) => {
      opener = trig || document.activeElement;
      input.value = '';
      filter('');
      d.removeAttribute('data-closing');
      if (!d.open && d.showModal) {
        d.showModal();
        set('open');
        if (!locked) { C.scrollLock.acquire(); locked = true; }
        if (!C.dialogs.includes(d)) C.dialogs.push(d);
        C.syncNestedDialogs();
        C.layers.push({ el: d, isDialog: true, closeOnEsc: true, closeOnOutside: false, onDismiss: () => C.closeDialog(d) });
        input.focus();
      }
    };
    const pick = (el) => {
      if (!el || el.hasAttribute('data-disabled')) return;
      const href = el.getAttribute('href');
      dispatchEvent(new CustomEvent('ch-command-select', { detail: { id: el.id, label: el.dataset.label || el.textContent.trim(), href } }));
      C.closeDialog(d);
      if (href) location.assign(href);
    };
    C.scrollLock.overscroll(d, ac.signal);
    document.addEventListener('click', (e) => {
      const b = e.target instanceof Element ? e.target.closest(`[data-open-command="${CSS.escape(id)}"]`) : null;
      if (b) { e.preventDefault(); open(b); }
    }, { signal: ac.signal });
    if (key) {
      document.addEventListener('keydown', (e) => {
        if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === key) {
          e.preventDefault();
          if (d.open) C.closeDialog(d); else open(document.activeElement);
        }
      }, { signal: ac.signal });
    }
    input.addEventListener('input', () => filter(input.value), { signal: ac.signal });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') { e.preventDefault(); C.closeDialog(d); return; }
      if (e.key === 'Enter') { const c = d.querySelector('[data-highlighted]'); if (c) { e.preventDefault(); pick(c); } return; }
      const vis = visible();
      const n = C.roving(vis, vis.find((x) => x.hasAttribute('data-highlighted')) || null, e.key, { vertical: true });
      if (n) { e.preventDefault(); hl(n); }
    }, { signal: ac.signal });

    d.addEventListener('pointermove', (e) => {
      const el = e.target instanceof Element ? e.target.closest('[data-command-item]') : null;
      if (el && !el.hidden && !el.hasAttribute('data-disabled')) hl(el);
    }, { signal: ac.signal });
    d.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target.closest('[data-command-item]') : null;
      if (el) { e.preventDefault(); pick(el); }
    }, { signal: ac.signal });
    d.addEventListener('pointerdown', (e) => { downOut = C.layers.isTop(d) && C.isOutside(e, d); }, { signal: ac.signal });
    d.addEventListener('pointerup', (e) => { if (downOut && C.layers.isTop(d) && C.isOutside(e, d)) C.closeDialog(d); downOut = false; }, { signal: ac.signal });
    d.addEventListener('cancel', (e) => {
      if (!C.layers.isTop(d)) { e.preventDefault(); return; }
      if (!C.topExit()) { e.preventDefault(); C.closeDialog(d); }
    }, { signal: ac.signal });
    d.addEventListener('close', () => {
      C.layers.pop(d);
      const i = C.dialogs.indexOf(d);
      if (i >= 0) C.dialogs.splice(i, 1);
      C.syncNestedDialogs();
      if (locked) { C.scrollLock.release(); locked = false; }
      d.returnValue = '';
      d.removeAttribute('data-closing');
      set('closed');
      if (opener?.isConnected && opener.focus) opener.focus();
    }, { signal: ac.signal });
    ac.signal.addEventListener('abort', () => { if (locked) { C.scrollLock.release(); locked = false; } C.layers.pop(d); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-command')) customElements.define('ch-command', ChCommand);
