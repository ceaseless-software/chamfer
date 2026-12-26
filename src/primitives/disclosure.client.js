class CkDisclosure extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-disclosure-trigger]');
    const panel = this.querySelector('[data-disclosure-panel]');
    if (!trigger || !panel) return;

    const setOpen = (open, returnFocus) => {
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      panel.hidden = !open;
      if (!open && returnFocus) trigger.focus();
    };

    trigger.addEventListener(
      'click',
      () => {
        setOpen(panel.hidden, false);
      },
      { signal: ac.signal }
    );

    document.addEventListener(
      'click',
      (event) => {
        if (!panel.hidden && event.target instanceof Node && !this.contains(event.target)) {
          setOpen(false, false);
        }
      },
      { signal: ac.signal }
    );

    this.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'Escape' && !panel.hidden) {
          event.preventDefault();
          setOpen(false, true);
        }
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ck-disclosure')) {
  customElements.define('ck-disclosure', CkDisclosure);
}
