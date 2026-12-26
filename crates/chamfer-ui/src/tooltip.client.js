class ChTooltip extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const tip = this.querySelector('[data-tooltip-content]');
    const trigger = this.querySelector('button, a, input, [tabindex]') || this.firstElementChild;
    if (!tip || !trigger || trigger === tip) return;

    const delay = Number(this.dataset.delayMs || '0');
    if (tip.id) trigger.setAttribute('aria-describedby', tip.id);

    let openT = null;
    let closeT = null;
    const clear = () => {
      if (openT) { clearTimeout(openT); openT = null; }
      if (closeT) { clearTimeout(closeT); closeT = null; }
    };

    const forceClose = () => {
      clear();
      if (window.__chActiveTip === this) window.__chActiveTip = null;
      this.dataset.state = 'closed';
      tip.dataset.state = 'closed';
      window.__chTipLastClosed = Date.now();
      window.__chHide(tip, 280);
    };
    this._chClose = forceClose;

    const scheduleClose = () => {
      if (openT) { clearTimeout(openT); openT = null; }
      if (closeT) clearTimeout(closeT);
      closeT = setTimeout(forceClose, 120);
    };

    const setOpen = (instant) => {
      clear();
      if (window.__chActiveTip && window.__chActiveTip !== this) {
        window.__chActiveTip._chClose?.();
      }
      window.__chActiveTip = this;
      if (instant) tip.setAttribute('data-instant', '');
      else tip.removeAttribute('data-instant');
      tip.removeAttribute('data-closing');
      tip.hidden = false;
      this.dataset.state = 'open';
      tip.dataset.state = 'open';
    };

    const isWarm = () =>
      Boolean(window.__chActiveTip && window.__chActiveTip !== this) ||
      (typeof window.__chTipLastClosed === 'number' && Date.now() - window.__chTipLastClosed < 300);

    const scheduleOpen = () => {
      if (closeT) { clearTimeout(closeT); closeT = null; }
      if (isWarm()) { setOpen(true); return; }
      if (delay > 0) {
        if (openT) clearTimeout(openT);
        openT = setTimeout(() => setOpen(false), delay);
      } else {
        setOpen(false);
      }
    };

    trigger.addEventListener('pointerenter', scheduleOpen, { signal: ac.signal });
    trigger.addEventListener('pointerleave', scheduleClose, { signal: ac.signal });
    tip.addEventListener('pointerenter', () => { if (closeT) { clearTimeout(closeT); closeT = null; } }, { signal: ac.signal });
    tip.addEventListener('pointerleave', scheduleClose, { signal: ac.signal });
    trigger.addEventListener('focus', () => setOpen(isWarm()), { signal: ac.signal });
    trigger.addEventListener('blur', forceClose, { signal: ac.signal });
    this.addEventListener('keydown', (e) => { if (e.key === 'Escape' && this.dataset.state === 'open') forceClose(); }, { signal: ac.signal });
    ac.signal.addEventListener('abort', clear);
  }
  disconnectedCallback() {
    if (window.__chActiveTip === this) window.__chActiveTip = null;
    this._ac?.abort();
  }
}

if (!customElements.get('ch-tooltip')) customElements.define('ch-tooltip', ChTooltip);
