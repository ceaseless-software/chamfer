class ChMenu extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-menu-trigger]');
    const menu = this.querySelector('[data-menu-content]');
    if (!trigger || !menu) return;

    const isOpen = () => this.dataset.state === 'open';
    const enabled = () =>
      Array.from(menu.querySelectorAll('[role="menuitem"]')).filter(
        (el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true'
      );

    const highlight = (target) => {
      for (const el of menu.querySelectorAll('[role="menuitem"]')) {
        if (el === target) {
          el.setAttribute('data-highlighted', '');
          el.tabIndex = 0;
          el.focus({ preventScroll: true });
        } else {
          el.removeAttribute('data-highlighted');
          el.tabIndex = -1;
        }
      }
    };

    const setOpen = (open, focusIdx) => {
      const s = open ? 'open' : 'closed';
      this.dataset.state = s;
      trigger.dataset.state = s;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      menu.dataset.state = s;
      if (open) {
        menu.removeAttribute('data-closing');
        menu.hidden = false;
        window.__chPos(this, trigger, menu, 'bottom');
        if (focusIdx !== null) {
          const items = enabled();
          if (items.length) highlight(items[focusIdx < 0 ? items.length - 1 : focusIdx]);
        }
        return;
      }
      menu.querySelectorAll('[role="menuitem"]').forEach((el) => el.removeAttribute('data-highlighted'));
      window.__chHide(menu, 400);
    };

    let ta = '';
    let taT = null;

    trigger.addEventListener('click', (e) => {
      e.stopPropagation();
      setOpen(!isOpen(), null);
    }, { signal: ac.signal });

    trigger.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        setOpen(true, 0);
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        setOpen(true, -1);
      } else if (e.key === 'Escape' && isOpen()) {
        e.preventDefault();
        setOpen(false, null);
      }
    }, { signal: ac.signal });

    menu.addEventListener('pointermove', (e) => {
      const el = e.target instanceof Element ? e.target.closest('[role="menuitem"]') : null;
      if (el && !el.hasAttribute('data-disabled')) highlight(el);
    }, { signal: ac.signal });

    menu.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target.closest('[role="menuitem"]') : null;
      if (!el) return;
      if (el.hasAttribute('data-disabled')) { e.preventDefault(); return; }
      setOpen(false, null);
      trigger.focus();
    }, { signal: ac.signal });

    menu.addEventListener('keydown', (e) => {
      const items = enabled();
      if (!items.length) return;
      const i = items.indexOf(document.activeElement);
      if (e.key === 'ArrowDown') { e.preventDefault(); highlight(items[(i + 1) % items.length]); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); highlight(items[(i - 1 + items.length) % items.length]); }
      else if (e.key === 'Home') { e.preventDefault(); highlight(items[0]); }
      else if (e.key === 'End') { e.preventDefault(); highlight(items[items.length - 1]); }
      else if (e.key === 'Escape') { e.preventDefault(); setOpen(false, null); trigger.focus(); }
      else if (e.key === 'Tab') { setOpen(false, null); }
      else if (e.key.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
        ta += e.key.toLowerCase();
        if (taT) clearTimeout(taT);
        taT = setTimeout(() => { ta = ''; }, 500);
        const m = items.find((el) => el.textContent.trim().toLowerCase().startsWith(ta));
        if (m) highlight(m);
      }
    }, { signal: ac.signal });

    document.addEventListener('pointerdown', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false, null); }, { signal: ac.signal });
    document.addEventListener('focusin', (e) => { if (isOpen() && !this.contains(e.target)) setOpen(false, null); }, { signal: ac.signal });
    const onView = () => { if (isOpen()) window.__chPos(this, trigger, menu, 'bottom'); };
    window.addEventListener('scroll', onView, { capture: true, passive: true, signal: ac.signal });
    window.addEventListener('resize', onView, { signal: ac.signal });
    ac.signal.addEventListener('abort', () => { if (taT) clearTimeout(taT); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-menu')) customElements.define('ch-menu', ChMenu);
