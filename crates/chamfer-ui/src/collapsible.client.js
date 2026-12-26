class ChCollapsible extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const C = window.__ch;
    const trigger = this.querySelector('[data-collapsible-trigger]');
    const panel = this.querySelector('[data-collapsible-content]');
    if (!trigger || !panel) return;

    const setOpen = (open) => {
      const state = open ? 'open' : 'closed';
      this.dataset.state = state;
      trigger.dataset.state = state;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      panel.dataset.state = state;
      if (open) { panel.removeAttribute('data-closing'); panel.hidden = false; }
      else C.hide(panel, 450);
    };

    trigger.addEventListener('click', () => {
      if (!trigger.disabled) setOpen(trigger.getAttribute('aria-expanded') !== 'true');
    }, { signal: ac.signal });

    this.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && this.dataset.state === 'open') { e.preventDefault(); setOpen(false); trigger.focus(); }
    }, { signal: ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-collapsible')) customElements.define('ch-collapsible', ChCollapsible);
