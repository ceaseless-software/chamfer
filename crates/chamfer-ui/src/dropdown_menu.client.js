class ChMenu extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-menu-trigger]');
    const menu = this.querySelector('[data-menu-content]');
    if (!trigger || !menu) return;

    const isOpen = () => this.dataset.state === 'open';

    const enabledItems = () =>
      Array.from(menu.querySelectorAll('[role="menuitem"]')).filter(
        (el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true'
      );

    const setHighlight = (target) => {
      for (const el of menu.querySelectorAll('[role="menuitem"]')) {
        if (el === target) {
          el.setAttribute('data-highlighted', '');
          el.tabIndex = 0;
          el.focus();
        } else {
          el.removeAttribute('data-highlighted');
          el.tabIndex = -1;
        }
      }
    };

    const setOpen = async (open, focusFirst) => {
      const state = open ? 'open' : 'closed';
      this.dataset.state = state;
      trigger.dataset.state = state;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (open) {
        menu.removeAttribute('data-closing');
        menu.hidden = false;
        menu.dataset.state = 'open';
        if (focusFirst) {
          const items = enabledItems();
          if (items.length > 0) setHighlight(items[0]);
        }
        return;
      }
      menu.dataset.state = 'closed';
      for (const el of menu.querySelectorAll('[role="menuitem"]')) {
        el.removeAttribute('data-highlighted');
      }
      window.__chHide(menu, 400);
    };

    let typeahead = '';
    let typeTimer = null;

    trigger.addEventListener(
      'click',
      (event) => {
        event.stopPropagation();
        setOpen(!isOpen(), true);
      },
      { signal: ac.signal }
    );

    trigger.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'ArrowDown' || event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          setOpen(true, true);
        }
      },
      { signal: ac.signal }
    );

    menu.addEventListener(
      'pointermove',
      (event) => {
        const el = event.target instanceof Element ? event.target.closest('[role="menuitem"]') : null;
        if (el && !el.hasAttribute('data-disabled')) {
          setHighlight(el);
        }
      },
      { signal: ac.signal }
    );

    menu.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target.closest('[role="menuitem"]') : null;
        if (!el) return;
        if (el.hasAttribute('data-disabled')) {
          event.preventDefault();
          return;
        }
        setOpen(false, false);
        trigger.focus();
      },
      { signal: ac.signal }
    );

    menu.addEventListener(
      'keydown',
      (event) => {
        const items = enabledItems();
        if (items.length === 0) return;
        const active = document.activeElement;
        const idx = items.indexOf(active);

        if (event.key === 'ArrowDown') {
          event.preventDefault();
          setHighlight(items[(idx + 1) % items.length]);
        } else if (event.key === 'ArrowUp') {
          event.preventDefault();
          setHighlight(items[(idx - 1 + items.length) % items.length]);
        } else if (event.key === 'Home') {
          event.preventDefault();
          setHighlight(items[0]);
        } else if (event.key === 'End') {
          event.preventDefault();
          setHighlight(items[items.length - 1]);
        } else if (event.key === 'Escape') {
          event.preventDefault();
          setOpen(false, false);
          trigger.focus();
        } else if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
          typeahead += event.key.toLowerCase();
          if (typeTimer) clearTimeout(typeTimer);
          typeTimer = setTimeout(() => {
            typeahead = '';
          }, 500);
          const match = items.find((el) => el.textContent.trim().toLowerCase().startsWith(typeahead));
          if (match) setHighlight(match);
        }
      },
      { signal: ac.signal }
    );

    document.addEventListener(
      'click',
      (event) => {
        if (isOpen() && !this.contains(event.target)) {
          setOpen(false, false);
        }
      },
      { signal: ac.signal }
    );

    ac.signal.addEventListener('abort', () => {
      if (typeTimer) clearTimeout(typeTimer);
    });
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-menu')) {
  customElements.define('ch-menu', ChMenu);
}
