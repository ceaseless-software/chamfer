class ChTabs extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const tabs = () => Array.from(this.querySelectorAll('[role="tab"]'));
    const panels = () => Array.from(this.querySelectorAll('[role="tabpanel"]'));

    const activate = (targetTab, moveFocus) => {
      const targetId = targetTab.getAttribute('aria-controls');
      for (const tab of tabs()) {
        const active = tab === targetTab;
        tab.setAttribute('aria-selected', active ? 'true' : 'false');
        tab.setAttribute('tabindex', active ? '0' : '-1');
      }
      for (const panel of panels()) {
        panel.hidden = panel.id !== targetId;
      }
      if (moveFocus) targetTab.focus();
    };

    this.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const tab = el?.closest('[role="tab"]');
        if (tab && this.contains(tab)) {
          activate(tab, false);
        }
      },
      { signal: ac.signal }
    );

    this.addEventListener(
      'keydown',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const current = el?.closest('[role="tab"]');
        if (!current || !this.contains(current)) return;

        const list = tabs();
        const idx = list.indexOf(current);
        if (idx === -1) return;

        let next = null;
        if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
          next = list[(idx + 1) % list.length];
        } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
          next = list[(idx - 1 + list.length) % list.length];
        } else if (event.key === 'Home') {
          next = list[0];
        } else if (event.key === 'End') {
          next = list[list.length - 1];
        }

        if (next) {
          event.preventDefault();
          activate(next, true);
        }
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-tabs')) {
  customElements.define('ch-tabs', ChTabs);
}
