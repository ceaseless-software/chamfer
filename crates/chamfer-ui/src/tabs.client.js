class ChTabs extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const list = this.querySelector('[role="tablist"]');
    const tabs = Array.from(this.querySelectorAll('[role="tab"]'));
    if (!list || tabs.length === 0) return;

    const select = (target, focus) => {
      for (const tab of tabs) {
        const active = tab === target;
        tab.setAttribute('aria-selected', active ? 'true' : 'false');
        tab.dataset.state = active ? 'active' : 'inactive';
        tab.tabIndex = active ? 0 : -1;
        const panelId = tab.getAttribute('aria-controls');
        if (panelId) {
          const panel = this.querySelector(`#${CSS.escape(panelId)}`);
          if (panel) {
            panel.hidden = !active;
            panel.dataset.state = active ? 'active' : 'inactive';
          }
        }
      }
      if (focus) target.focus();
    };

    for (const tab of tabs) {
      tab.addEventListener(
        'click',
        () => select(tab, false),
        { signal: ac.signal }
      );
      tab.addEventListener(
        'keydown',
        (event) => {
          const idx = tabs.indexOf(tab);
          if (idx === -1) return;
          const orient = list.getAttribute('aria-orientation') || this.dataset.orientation || 'horizontal';
          const prevKey = orient === 'vertical' ? 'ArrowUp' : 'ArrowLeft';
          const nextKey = orient === 'vertical' ? 'ArrowDown' : 'ArrowRight';
          let next = null;
          if (event.key === nextKey || event.key === 'ArrowRight' || event.key === 'ArrowDown') {
            next = tabs[(idx + 1) % tabs.length];
          } else if (event.key === prevKey || event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
            next = tabs[(idx - 1 + tabs.length) % tabs.length];
          } else if (event.key === 'Home') {
            next = tabs[0];
          } else if (event.key === 'End') {
            next = tabs[tabs.length - 1];
          }
          if (next) {
            event.preventDefault();
            select(next, true);
          }
        },
        { signal: ac.signal }
      );
    }
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-tabs')) {
  customElements.define('ch-tabs', ChTabs);
}
