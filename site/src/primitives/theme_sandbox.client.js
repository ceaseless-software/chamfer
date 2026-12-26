class ChThemeSandbox extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const stage = this.querySelector('[data-sandbox-stage]');
    const label = this.querySelector('[data-skin-label]');
    const buttons = () => Array.from(this.querySelectorAll('[data-set-skin]'));

    if (!stage) return;

    this.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const btn = el?.closest('[data-set-skin]');
        if (!btn || !this.contains(btn)) return;

        const skin = btn.getAttribute('data-set-skin') || 'unstyled';
        const skinName = btn.getAttribute('data-skin-name') || skin;
        const orientation = btn.getAttribute('data-orientation') || 'horizontal';
        stage.setAttribute('data-theme', skin);
        if (skin === 'unstyled') {
          stage.removeAttribute('data-theme-styled');
        } else {
          stage.setAttribute('data-theme-styled', '');
        }
        for (const other of buttons()) {
          other.setAttribute('aria-pressed', other === btn ? 'true' : 'false');
        }
        const tablist = stage.querySelector('[role="tablist"]');
        if (tablist) {
          if (skin === 'unstyled') {
            tablist.removeAttribute('aria-orientation');
          } else {
            tablist.setAttribute('aria-orientation', orientation);
          }
        }
        if (label) label.textContent = skinName;
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-theme-sandbox')) {
  customElements.define('ch-theme-sandbox', ChThemeSandbox);
}
