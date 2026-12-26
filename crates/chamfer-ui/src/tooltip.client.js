class ChTooltip extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const tip = this.querySelector('[data-tooltip-content]');
    const trigger = this.querySelector('button, a, input, [tabindex]') || this.firstElementChild;
    if (!tip || !trigger || trigger === tip) return;

    const C = window.__ch;
    const opts = { side: this.dataset.side || 'top', align: 'center', offset: 8 };
    const delay = Number(this.dataset.delayMs || '0');
    if (tip.id) trigger.setAttribute('aria-describedby', tip.id);

    let openT = null, closeT = null;
    const clear = () => {
      if (openT) { clearTimeout(openT); openT = null; }
      if (closeT) { clearTimeout(closeT); closeT = null; }
    };

    const forceClose = () => {
      clear();
      C.layers.pop(tip);
      if (C.activeTip === this) C.activeTip = null;
      this.dataset.state = 'closed';
      tip.dataset.state = 'closed';
      C.tipClosedAt = Date.now();
      C.hide(tip, 280);
    };
    this._chClose = forceClose;

    const scheduleClose = () => {
      if (openT) { clearTimeout(openT); openT = null; }
      if (closeT) clearTimeout(closeT);
      closeT = setTimeout(forceClose, 120);
    };

    const setOpen = (instant) => {
      clear();
      if (C.activeTip && C.activeTip !== this) C.activeTip._chClose?.();
      C.activeTip = this;
      if (instant) tip.setAttribute('data-instant', ''); else tip.removeAttribute('data-instant');
      this.dataset.state = 'open';
      tip.dataset.state = 'open';
      C.float.show(this, trigger, tip, opts);
      C.layers.push({ el: tip, branch: this, closeOnEsc: true, closeOnOutside: false, onDismiss: forceClose });
    };

    const isWarm = () => (C.activeTip && C.activeTip !== this) || Date.now() - C.tipClosedAt < 300;
    const scheduleOpen = () => {
      if (closeT) { clearTimeout(closeT); closeT = null; }
      if (isWarm()) { setOpen(true); return; }
      if (delay > 0) {
        if (openT) clearTimeout(openT);
        openT = setTimeout(() => setOpen(false), delay);
      } else setOpen(false);
    };

    trigger.addEventListener('pointerenter', scheduleOpen, { signal: ac.signal });
    trigger.addEventListener('pointerleave', scheduleClose, { signal: ac.signal });
    tip.addEventListener('pointerenter', () => { if (closeT) { clearTimeout(closeT); closeT = null; } }, { signal: ac.signal });
    tip.addEventListener('pointerleave', scheduleClose, { signal: ac.signal });
    trigger.addEventListener('focus', () => setOpen(isWarm()), { signal: ac.signal });
    trigger.addEventListener('blur', forceClose, { signal: ac.signal });
    C.float.watch(() => this.dataset.state === 'open', () => C.float.position(this, trigger, tip, opts), ac.signal);
    ac.signal.addEventListener('abort', () => { clear(); C.layers.pop(tip); });
  }
  disconnectedCallback() {
    if (window.__ch?.activeTip === this) window.__ch.activeTip = null;
    this._ac?.abort();
  }
}

if (!customElements.get('ch-tooltip')) customElements.define('ch-tooltip', ChTooltip);
