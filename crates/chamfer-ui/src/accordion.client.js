window.__chHide =
  window.__chHide ||
  (async (el, ms = 420) => {
    if (el.hidden) return;
    el.setAttribute('data-closing', '');
    const anims = el.getAnimations ? el.getAnimations() : [];
    if (anims.length > 0) {
      await Promise.race([
        Promise.allSettled(anims.map((a) => a.finished)),
        new Promise((r) => setTimeout(r, ms)),
      ]);
    }
    if (el.hasAttribute('data-closing')) {
      el.removeAttribute('data-closing');
      el.hidden = true;
    }
  });

class ChAccordion extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const mode = this.dataset.accordionMode || 'single';
    const triggers = Array.from(this.querySelectorAll('[data-accordion-trigger]'));
    if (triggers.length === 0) return;

    const setOpen = (trigger, open) => {
      const state = open ? 'open' : 'closed';
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      trigger.dataset.state = state;
      const item = trigger.closest('[data-accordion-item]');
      if (item) item.dataset.state = state;
      const panelId = trigger.getAttribute('aria-controls');
      if (panelId) {
        const panel = this.querySelector(`#${CSS.escape(panelId)}`);
        if (panel) {
          panel.dataset.state = state;
          if (open) {
            panel.removeAttribute('data-closing');
            panel.hidden = false;
          } else {
            window.__chHide(panel, 450);
          }
        }
      }
    };

    for (const trigger of triggers) {
      trigger.addEventListener(
        'click',
        () => {
          if (trigger.disabled) return;
          const nextOpen = trigger.getAttribute('aria-expanded') !== 'true';
          if (nextOpen && mode === 'single') {
            for (const other of triggers) {
              if (other !== trigger) setOpen(other, false);
            }
          }
          setOpen(trigger, nextOpen);
        },
        { signal: ac.signal }
      );

      trigger.addEventListener(
        'keydown',
        (event) => {
          const enabled = triggers.filter((t) => !t.disabled);
          const idx = enabled.indexOf(trigger);
          if (idx === -1) return;
          let target = null;
          if (event.key === 'ArrowDown') {
            target = enabled[(idx + 1) % enabled.length];
          } else if (event.key === 'ArrowUp') {
            target = enabled[(idx - 1 + enabled.length) % enabled.length];
          } else if (event.key === 'Home') {
            target = enabled[0];
          } else if (event.key === 'End') {
            target = enabled[enabled.length - 1];
          }
          if (target) {
            event.preventDefault();
            target.focus();
          }
        },
        { signal: ac.signal }
      );
    }
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-accordion')) {
  customElements.define('ch-accordion', ChAccordion);
}
