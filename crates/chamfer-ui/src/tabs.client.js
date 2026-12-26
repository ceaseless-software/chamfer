class ChTabs extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const C = window.__ch;
    const list = this.querySelector('[role="tablist"]');
    const tabs = Array.from(this.querySelectorAll('[role="tab"]'));
    if (!list || !tabs.length) return;

    const select = (target, focus) => {
      for (const tab of tabs) {
        const active = tab === target;
        tab.setAttribute('aria-selected', active ? 'true' : 'false');
        tab.dataset.state = active ? 'active' : 'inactive';
        tab.tabIndex = active ? 0 : -1;
        const id = tab.getAttribute('aria-controls');
        const panel = id ? this.querySelector(`#${CSS.escape(id)}`) : null;
        if (panel) { panel.hidden = !active; panel.dataset.state = active ? 'active' : 'inactive'; }
      }
      if (focus) target.focus();
    };

    for (const tab of tabs) {
      tab.addEventListener('click', () => {
        if (!tab.disabled && tab.getAttribute('aria-disabled') !== 'true') select(tab, false);
      }, { signal: ac.signal });

      tab.addEventListener('keydown', (e) => {
        const enabled = tabs.filter((t) => !t.disabled && t.getAttribute('aria-disabled') !== 'true');
        const vert = (list.getAttribute('aria-orientation') || this.dataset.orientation || 'horizontal') === 'vertical';
        const rtl = !vert && getComputedStyle(list).direction === 'rtl';
        const next = C.roving(enabled, tab, e.key, { vertical: vert, rtl });
        if (next) { e.preventDefault(); select(next, true); }
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-tabs')) customElements.define('ch-tabs', ChTabs);
