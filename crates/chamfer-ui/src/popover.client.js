class ChPopover extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-popover-trigger]');
    const panel = this.querySelector('[data-popover-content]');
    if (!trigger || !panel) return;

    const C = window.__ch;
    const opts = { side: this.dataset.side || 'bottom', align: this.dataset.align || 'start', offset: 6 };
    const isOpen = () => this.dataset.state === 'open';
    const pos = () => C.float.position(this, trigger, panel, opts);

    const setOpen = (open, restoreFocus) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      panel.dataset.state = s;
      if (open) {
        C.float.show(this, trigger, panel, opts);
        C.layers.push({ el: panel, branch: this, closeOnEsc: true, closeOnOutside: true, onDismiss: (r) => setOpen(false, r === 'escape') });
      } else {
        C.layers.pop(panel);
        C.hide(panel, 400);
        if (restoreFocus) trigger.focus();
      }
    };

    trigger.addEventListener('click', (e) => { e.stopPropagation(); setOpen(!isOpen(), false); }, { signal: ac.signal });
    C.float.watch(isOpen, pos, ac.signal);
    ac.signal.addEventListener('abort', () => C.layers.pop(panel));
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-popover')) customElements.define('ch-popover', ChPopover);
