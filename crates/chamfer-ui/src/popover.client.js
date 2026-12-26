class ChPopover extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-popover-trigger]');
    const panel = this.querySelector('[data-popover-content]');
    if (!trigger || !panel) return;

    const pref = this.dataset.side || 'bottom';
    const isOpen = () => this.dataset.state === 'open';
    const pos = () => window.__chPos(this, trigger, panel, pref);

    const setOpen = (open) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      panel.dataset.state = s;
      if (open) {
        panel.removeAttribute('data-closing');
        panel.hidden = false;
        pos();
      } else {
        window.__chHide(panel, 400);
      }
    };

    trigger.addEventListener('click', (e) => { e.stopPropagation(); setOpen(!isOpen()); }, { signal: ac.signal });
    document.addEventListener('pointerdown', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false); }, { signal: ac.signal });
    document.addEventListener('focusin', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false); }, { signal: ac.signal });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && isOpen()) { setOpen(false); trigger.focus(); } }, { signal: ac.signal });
    const onView = () => { if (isOpen()) pos(); };
    window.addEventListener('scroll', onView, { capture: true, passive: true, signal: ac.signal });
    window.addEventListener('resize', onView, { signal: ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-popover')) customElements.define('ch-popover', ChPopover);
