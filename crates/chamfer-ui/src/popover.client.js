class ChPopover extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-popover-trigger]');
    const panel = this.querySelector('[data-popover-content]');
    if (!trigger || !panel) return;

    const preferredSide = this.dataset.side || 'bottom';

    const position = () => {
      const box = trigger.getBoundingClientRect();
      const ph = panel.offsetHeight || 160;
      const pw = panel.offsetWidth || 200;
      let side = preferredSide;
      if (preferredSide === 'bottom' && box.bottom + ph + 8 > window.innerHeight && box.top > ph) {
        side = 'top';
      } else if (preferredSide === 'top' && box.top - ph - 8 < 0 && window.innerHeight - box.bottom > ph) {
        side = 'bottom';
      } else if (preferredSide === 'right' && box.right + pw + 8 > window.innerWidth && box.left > pw) {
        side = 'left';
      } else if (preferredSide === 'left' && box.left - pw - 8 < 0 && window.innerWidth - box.right > pw) {
        side = 'right';
      }
      this.dataset.side = side;
      panel.dataset.side = side;
    };

    const isOpen = () => this.dataset.state === 'open';

    const setOpen = async (open) => {
      const state = open ? 'open' : 'closed';
      this.dataset.state = state;
      trigger.dataset.state = state;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (open) {
        panel.removeAttribute('data-closing');
        panel.hidden = false;
        panel.dataset.state = 'open';
        position();
        return;
      }
      panel.dataset.state = 'closed';
      window.__chHide(panel, 400);
    };

    trigger.addEventListener(
      'click',
      (event) => {
        event.stopPropagation();
        setOpen(!isOpen());
      },
      { signal: ac.signal }
    );

    document.addEventListener(
      'click',
      (event) => {
        if (isOpen() && !this.contains(event.target)) {
          setOpen(false);
        }
      },
      { signal: ac.signal }
    );

    document.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'Escape' && isOpen()) {
          setOpen(false);
          trigger.focus();
        }
      },
      { signal: ac.signal }
    );

    const onViewport = () => {
      if (isOpen()) position();
    };
    window.addEventListener('scroll', onViewport, { capture: true, passive: true, signal: ac.signal });
    window.addEventListener('resize', onViewport, { signal: ac.signal });
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-popover')) {
  customElements.define('ch-popover', ChPopover);
}
