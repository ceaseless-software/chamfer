class ChTooltip extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const tip = this.querySelector('[data-tooltip-content]');
    const trigger = this.querySelector('button, a, input, [tabindex]') || this.firstElementChild;
    if (!tip || !trigger || trigger === tip) return;

    const delay = Number(this.dataset.delayMs || '0');
    if (tip.id) {
      trigger.setAttribute('aria-describedby', tip.id);
    }

    let timer = null;

    const setOpen = (open) => {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
      const state = open ? 'open' : 'closed';
      this.dataset.state = state;
      tip.dataset.state = state;
      tip.hidden = !open;
    };

    const scheduleOpen = () => {
      if (delay > 0) {
        if (timer) clearTimeout(timer);
        timer = setTimeout(() => setOpen(true), delay);
      } else {
        setOpen(true);
      }
    };

    trigger.addEventListener('pointerenter', scheduleOpen, { signal: ac.signal });
    trigger.addEventListener('pointerleave', () => setOpen(false), { signal: ac.signal });
    trigger.addEventListener('focus', () => setOpen(true), { signal: ac.signal });
    trigger.addEventListener('blur', () => setOpen(false), { signal: ac.signal });
    this.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'Escape' && !tip.hidden) {
          setOpen(false);
        }
      },
      { signal: ac.signal }
    );

    ac.signal.addEventListener('abort', () => {
      if (timer) clearTimeout(timer);
    });
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-tooltip')) {
  customElements.define('ch-tooltip', ChTooltip);
}
