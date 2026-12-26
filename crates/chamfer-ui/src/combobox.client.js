class ChCombobox extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const input = this.querySelector('[data-combobox-input]');
    const list = this.querySelector('[data-combobox-list]');
    const hidden = this.querySelector('[data-combobox-value]');
    const empty = this.querySelector('[data-combobox-empty]');
    if (!input || !list) return;

    const C = window.__ch;
    const initVal = hidden ? hidden.value : '';
    const initLabel = input.value;
    const opts = { side: 'bottom', align: 'start', offset: 6 };
    const isOpen = () => this.dataset.state === 'open';
    const all = () => Array.from(list.querySelectorAll('[role="option"]'));
    const visible = () => all().filter((el) => !el.hidden && !el.hasAttribute('data-disabled'));
    const pos = () => C.float.position(this, input, list, opts);

    const hl = (el) => {
      for (const o of all()) o.removeAttribute('data-highlighted');
      if (el) {
        el.setAttribute('data-highlighted', '');
        input.setAttribute('aria-activedescendant', el.id || '');
        el.scrollIntoView?.({ block: 'nearest' });
      } else {
        input.removeAttribute('aria-activedescendant');
      }
    };

    const isAsync = () => this.hasAttribute('data-async');
    let queryTimer = null;

    const refreshEmpty = () => {
      const shown = all().filter((el) => !el.hidden).length;
      if (empty) empty.hidden = shown > 0;
      if (isOpen()) pos();
      const vis = visible();
      hl(vis[0] || null);
    };

    const filter = (q) => {
      if (isAsync()) {
        clearTimeout(queryTimer);
        queryTimer = setTimeout(() => {
          this.dispatchEvent(
            new CustomEvent('ch-combobox-query', {
              bubbles: true,
              detail: { query: q },
            })
          );
        }, 200);
        return;
      }
      const nq = q.trim().toLowerCase();
      let shown = 0;
      for (const el of all()) {
        const match = !nq || (el.dataset.label || el.textContent).toLowerCase().includes(nq);
        el.hidden = !match;
        if (match) shown++;
      }
      if (empty) empty.hidden = shown > 0;
      if (isOpen()) pos();
      const vis = visible();
      hl(vis[0] || null);
    };

    const setOpen = (open) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      input.dataset.state = s;
      input.setAttribute('aria-expanded', open ? 'true' : 'false');
      list.dataset.state = s;
      if (open) {
        C.float.show(this, input, list, opts);
        C.layers.push({ el: list, branch: this, closeOnEsc: true, closeOnOutside: true, onDismiss: () => setOpen(false) });
        filter(input.value);
      } else {
        C.layers.pop(list);
        hl(null);
        C.hide(list, 350);
      }
    };

    const choose = (opt) => {
      if (!opt || opt.hasAttribute('data-disabled')) return;
      const val = opt.dataset.value || '';
      const label = opt.dataset.label || opt.textContent.trim();
      for (const el of all()) {
        const on = el === opt;
        el.setAttribute('aria-selected', on ? 'true' : 'false');
        el.dataset.state = on ? 'checked' : 'unchecked';
      }
      input.value = label;
      if (hidden) {
        hidden.value = val;
        hidden.dispatchEvent(new Event('change', { bubbles: true }));
      }
      setOpen(false);
    };

    input.addEventListener('focus', () => { if (!isOpen()) setOpen(true); }, { signal: ac.signal });
    input.addEventListener('input', () => { if (!isOpen()) setOpen(true); else filter(input.value); }, { signal: ac.signal });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && isOpen()) {
        const cur = list.querySelector('[data-highlighted]');
        if (cur) { e.preventDefault(); choose(cur); }
        return;
      }
      if ((e.key === 'ArrowDown' || e.key === 'ArrowUp') && !isOpen()) {
        e.preventDefault();
        setOpen(true);
        return;
      }
      const vis = visible();
      const cur = vis.find((x) => x.hasAttribute('data-highlighted')) || null;
      const next = C.roving(vis, cur, e.key, { vertical: true });
      if (next) { e.preventDefault(); hl(next); }
      else if (e.key === 'Tab' && isOpen()) setOpen(false);
    }, { signal: ac.signal });

    list.addEventListener('pointermove', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt && !opt.hidden && !opt.hasAttribute('data-disabled')) hl(opt);
    }, { signal: ac.signal });

    list.addEventListener('pointerdown', (e) => { e.preventDefault(); }, { signal: ac.signal });
    list.addEventListener('click', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt) choose(opt);
    }, { signal: ac.signal });

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => {
          if (hidden) hidden.value = initVal;
          input.value = initLabel;
        }, 0);
      }, { signal: ac.signal });
    }

    if ('MutationObserver' in window) {
      this._mo = new MutationObserver(() => {
        if (isAsync()) refreshEmpty();
      });
      this._mo.observe(list, { childList: true });
      ac.signal.addEventListener('abort', () => this._mo?.disconnect());
    }

    C.float.watch(isOpen, pos, ac.signal);
    ac.signal.addEventListener('abort', () => {
      clearTimeout(queryTimer);
      C.layers.pop(list);
    });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-combobox')) customElements.define('ch-combobox', ChCombobox);
