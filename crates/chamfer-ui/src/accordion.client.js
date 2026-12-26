window.__chHide =
  window.__chHide ||
  (async (el, ms = 420) => {
    if (el.hidden) return;
    el.setAttribute('data-closing', '');
    const a = el.getAnimations ? el.getAnimations() : [];
    if (a.length) await Promise.race([Promise.allSettled(a.map((x) => x.finished)), new Promise((r) => setTimeout(r, ms))]);
    if (el.hasAttribute('data-closing')) {
      el.removeAttribute('data-closing');
      el.hidden = true;
    }
  });

window.__chPos =
  window.__chPos ||
  ((host, trigger, panel, pref = 'bottom') => {
    const r = trigger.getBoundingClientRect();
    const h = panel.offsetHeight || 160;
    const w = panel.offsetWidth || 200;
    let side = pref;
    if (pref === 'bottom' && r.bottom + h + 8 > innerHeight && r.top > h) side = 'top';
    else if (pref === 'top' && r.top - h - 8 < 0 && innerHeight - r.bottom > h) side = 'bottom';
    else if (pref === 'right' && r.right + w + 8 > innerWidth && r.left > w) side = 'left';
    else if (pref === 'left' && r.left - w - 8 < 0 && innerWidth - r.right > w) side = 'right';
    host.dataset.side = side;
    panel.dataset.side = side;
  });

class ChAccordion extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const mode = this.dataset.accordionMode || 'single';
    const triggers = Array.from(this.querySelectorAll('[data-accordion-trigger]'));
    if (!triggers.length) return;

    const setOpen = (trigger, open) => {
      const state = open ? 'open' : 'closed';
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      trigger.dataset.state = state;
      const item = trigger.closest('[data-accordion-item]');
      if (item) item.dataset.state = state;
      const id = trigger.getAttribute('aria-controls');
      const panel = id ? this.querySelector(`#${CSS.escape(id)}`) : null;
      if (!panel) return;
      panel.dataset.state = state;
      if (open) {
        panel.removeAttribute('data-closing');
        panel.hidden = false;
      } else {
        window.__chHide(panel, 450);
      }
    };

    for (const trigger of triggers) {
      trigger.addEventListener('click', () => {
        if (trigger.disabled) return;
        const next = trigger.getAttribute('aria-expanded') !== 'true';
        if (next && mode === 'single') triggers.forEach((o) => o !== trigger && setOpen(o, false));
        setOpen(trigger, next);
      }, { signal: ac.signal });

      trigger.addEventListener('keydown', (e) => {
        const list = triggers.filter((t) => !t.disabled);
        const i = list.indexOf(trigger);
        if (i < 0) return;
        const next = e.key === 'ArrowDown' ? list[(i + 1) % list.length]
          : e.key === 'ArrowUp' ? list[(i - 1 + list.length) % list.length]
          : e.key === 'Home' ? list[0]
          : e.key === 'End' ? list[list.length - 1] : null;
        if (next) { e.preventDefault(); next.focus(); }
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-accordion')) customElements.define('ch-accordion', ChAccordion);
