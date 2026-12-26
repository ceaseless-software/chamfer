class ChSelect extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const trigger = this.querySelector('[data-select-trigger]');
    const list = this.querySelector('[data-select-list]');
    const valueEl = this.querySelector('[data-select-value]');
    const input = this.querySelector('[data-select-input]');
    if (!trigger || !list) return;

    const isOpen = () => this.dataset.state === 'open';

    const enabledOptions = () =>
      Array.from(list.querySelectorAll('[role="option"]')).filter(
        (el) => !el.hasAttribute('data-disabled') && el.getAttribute('aria-disabled') !== 'true'
      );

    const setHighlight = (target) => {
      for (const el of list.querySelectorAll('[role="option"]')) {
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

    const setOpen = async (open) => {
      const state = open ? 'open' : 'closed';
      this.dataset.state = state;
      trigger.dataset.state = state;
      trigger.setAttribute('aria-expanded', open ? 'true' : 'false');
      if (open) {
        list.removeAttribute('data-closing');
        list.hidden = false;
        list.dataset.state = 'open';
        const opts = enabledOptions();
        const current = opts.find((el) => el.getAttribute('aria-selected') === 'true') || opts[0];
        if (current) setHighlight(current);
        return;
      }
      list.dataset.state = 'closed';
      for (const el of list.querySelectorAll('[role="option"]')) {
        el.removeAttribute('data-highlighted');
      }
      window.__chHide(list, 400);
    };

    const choose = (opt) => {
      if (!opt || opt.hasAttribute('data-disabled')) return;
      const val = opt.dataset.value || '';
      const label = opt.dataset.label || opt.textContent.trim();
      for (const el of list.querySelectorAll('[role="option"]')) {
        const active = el === opt;
        el.setAttribute('aria-selected', active ? 'true' : 'false');
        el.dataset.state = active ? 'checked' : 'unchecked';
      }
      if (valueEl) valueEl.textContent = label;
      if (input) {
        input.value = val;
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      setOpen(false);
      trigger.focus();
    };

    let typeahead = '';
    let typeTimer = null;

    trigger.addEventListener(
      'click',
      (event) => {
        event.stopPropagation();
        setOpen(!isOpen());
      },
      { signal: ac.signal }
    );

    trigger.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp' || event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          setOpen(true);
        }
      },
      { signal: ac.signal }
    );

    list.addEventListener(
      'click',
      (event) => {
        const opt = event.target instanceof Element ? event.target.closest('[role="option"]') : null;
        if (opt) choose(opt);
      },
      { signal: ac.signal }
    );

    list.addEventListener(
      'pointermove',
      (event) => {
        const opt = event.target instanceof Element ? event.target.closest('[role="option"]') : null;
        if (opt && !opt.hasAttribute('data-disabled')) setHighlight(opt);
      },
      { signal: ac.signal }
    );

    list.addEventListener(
      'keydown',
      (event) => {
        const opts = enabledOptions();
        if (opts.length === 0) return;
        const idx = opts.indexOf(document.activeElement);
        if (event.key === 'ArrowDown') {
          event.preventDefault();
          setHighlight(opts[(idx + 1) % opts.length]);
        } else if (event.key === 'ArrowUp') {
          event.preventDefault();
          setHighlight(opts[(idx - 1 + opts.length) % opts.length]);
        } else if (event.key === 'Home') {
          event.preventDefault();
          setHighlight(opts[0]);
        } else if (event.key === 'End') {
          event.preventDefault();
          setHighlight(opts[opts.length - 1]);
        } else if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault();
          if (idx >= 0) choose(opts[idx]);
        } else if (event.key === 'Escape') {
          event.preventDefault();
          setOpen(false);
          trigger.focus();
        } else if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
          typeahead += event.key.toLowerCase();
          if (typeTimer) clearTimeout(typeTimer);
          typeTimer = setTimeout(() => {
            typeahead = '';
          }, 500);
          const match = opts.find((el) =>
            (el.dataset.label || el.textContent).trim().toLowerCase().startsWith(typeahead)
          );
          if (match) setHighlight(match);
        }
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

    ac.signal.addEventListener('abort', () => {
      if (typeTimer) clearTimeout(typeTimer);
    });
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-select')) {
  customElements.define('ch-select', ChSelect);
}
