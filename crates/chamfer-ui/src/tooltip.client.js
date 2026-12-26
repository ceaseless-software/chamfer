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

    const hideTip = () => {
      this.dataset.state = 'closed';
      tip.dataset.state = 'closed';
      window.__chTipLastClosed = Date.now();
      window.__chHide(tip, 300);
    };

    const setOpen = (open, instant) => {
      if (timer) {
        clearTimeout(timer);
        timer = null;
      }
      if (open) {
        if (instant) {
          tip.setAttribute('data-instant', '');
        } else {
          tip.removeAttribute('data-instant');
        }
        tip.removeAttribute('data-closing');
        tip.hidden = false;
        this.dataset.state = 'open';
        tip.dataset.state = 'open';
      } else {
        hideTip();
      }
    };

    const isWarm = () =>
      typeof window.__chTipLastClosed === 'number' &&
      Date.now() - window.__chTipLastClosed < 300;

    const scheduleOpen = () => {
      if (isWarm()) {
        setOpen(true, true);
        return;
      }
      if (delay > 0) {
        if (timer) clearTimeout(timer);
        timer = setTimeout(() => setOpen(true, false), delay);
      } else {
        setOpen(true, false);
      }
    };

    trigger.addEventListener('pointerenter', scheduleOpen, { signal: ac.signal });
    trigger.addEventListener('pointerleave', () => setOpen(false, false), { signal: ac.signal });
    trigger.addEventListener('focus', () => setOpen(true, isWarm()), { signal: ac.signal });
    trigger.addEventListener('blur', () => setOpen(false, false), { signal: ac.signal });
    this.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'Escape' && this.dataset.state === 'open') {
          setOpen(false, false);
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
