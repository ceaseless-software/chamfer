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

    const initVal = input ? input.value : '';
    const initLabel = valueEl ? valueEl.textContent : '';
    const isOpen = () => this.dataset.state === 'open';
    const enabled = () =>
      Array.from(list.querySelectorAll('[role="option"]')).filter(
        (el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true'
      );

    const highlight = (target) => {
      for (const el of list.querySelectorAll('[role="option"]')) {
        if (el === target) {
          el.setAttribute('data-highlighted', '');
          el.tabIndex = 0;
          el.focus({ preventScroll: true });
          if (el.scrollIntoView) el.scrollIntoView({ block: 'nearest' });
        } else {
          el.removeAttribute('data-highlighted');
          el.tabIndex = -1;
        }
      }
    };

    const setOpen = (open) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      list.dataset.state = s;
      if (open) {
        list.removeAttribute('data-closing');
        list.hidden = false;
        window.__chPos(this, trigger, list, 'bottom');
        const opts = enabled();
        const cur = opts.find((el) => el.getAttribute('aria-selected') === 'true') || opts[0];
        if (cur) highlight(cur);
        return;
      }
      list.querySelectorAll('[role="option"]').forEach((el) => el.removeAttribute('data-highlighted'));
      window.__chHide(list, 400);
    };

    const choose = (opt, close) => {
      if (!opt || opt.hasAttribute('data-disabled')) return;
      const val = opt.dataset.value || '';
      const label = opt.dataset.label || opt.textContent.trim();
      for (const el of list.querySelectorAll('[role="option"]')) {
        const active = el === opt;
        el.setAttribute('aria-selected', active ? 'true' : 'false');
        el.dataset.state = active ? 'checked' : 'unchecked';
      }
      if (valueEl) valueEl.textContent = label;
      if (input && close) {
        input.value = val;
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (close) { setOpen(false); trigger.focus(); }
    };

    let ta = '';
    let taT = null;

    trigger.addEventListener('click', (e) => { e.stopPropagation(); setOpen(!isOpen()); }, { signal: ac.signal });
    trigger.addEventListener('keydown', (e) => {
      if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) { e.preventDefault(); setOpen(true); }
    }, { signal: ac.signal });

    list.addEventListener('click', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt) choose(opt, true);
    }, { signal: ac.signal });

    list.addEventListener('pointermove', (e) => {
      const opt = e.target instanceof Element ? e.target.closest('[role="option"]') : null;
      if (opt && !opt.hasAttribute('data-disabled')) highlight(opt);
    }, { signal: ac.signal });

    list.addEventListener('keydown', (e) => {
      const opts = enabled();
      if (!opts.length) return;
      const i = opts.indexOf(document.activeElement);
      if (e.key === 'ArrowDown') { e.preventDefault(); highlight(opts[(i + 1) % opts.length]); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); highlight(opts[(i - 1 + opts.length) % opts.length]); }
      else if (e.key === 'Home') { e.preventDefault(); highlight(opts[0]); }
      else if (e.key === 'End') { e.preventDefault(); highlight(opts[opts.length - 1]); }
      else if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); if (i >= 0) choose(opts[i], true); }
      else if (e.key === 'Escape') { e.preventDefault(); setOpen(false); trigger.focus(); }
      else if (e.key === 'Tab') { setOpen(false); }
      else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        ta += e.key.toLowerCase();
        if (taT) clearTimeout(taT);
        taT = setTimeout(() => { ta = ''; }, 500);
        const m = opts.find((el) => (el.dataset.label || el.textContent).trim().toLowerCase().startsWith(ta));
        if (m) highlight(m);
      }
    }, { signal: ac.signal });

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => {
          const orig = Array.from(list.querySelectorAll('[role="option"]')).find((el) => (el.dataset.value || '') === initVal);
          if (orig) choose(orig, false);
          if (input) input.value = initVal;
          if (valueEl) valueEl.textContent = initLabel;
        }, 0);
      }, { signal: ac.signal });
    }

    document.addEventListener('pointerdown', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false); }, { signal: ac.signal });
    document.addEventListener('focusin', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false); }, { signal: ac.signal });
    const onView = () => { if (isOpen()) window.__chPos(this, trigger, list, 'bottom'); };
    window.addEventListener('scroll', onView, { capture: true, passive: true, signal: ac.signal });
    window.addEventListener('resize', onView, { signal: ac.signal });
    ac.signal.addEventListener('abort', () => { if (taT) clearTimeout(taT); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-select')) customElements.define('ch-select', ChSelect);
