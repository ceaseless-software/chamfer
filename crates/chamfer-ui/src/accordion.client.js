class ChAccordion extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const C = window.__ch;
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
      if (open) { panel.removeAttribute('data-closing'); panel.hidden = false; }
      else C.hide(panel, 450);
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
        const next = C.roving(list, trigger, e.key, { vertical: true });
        if (next) { e.preventDefault(); next.focus(); }
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-accordion')) customElements.define('ch-accordion', ChAccordion);
