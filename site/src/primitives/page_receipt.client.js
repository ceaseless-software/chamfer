class ChPageReceipt extends HTMLElement {
  connectedCallback() {
    this._measure = () => {
      const set = (key, value) => {
        const el = this.querySelector(`[data-receipt="${key}"]`);
        if (el) el.textContent = value;
      };
      const fmtKb = (bytes) => `${(bytes / 1024).toFixed(1)} KB`;
      const nav = performance.getEntriesByType('navigation')[0];
      if (nav) {
        const htmlBytes = nav.transferSize || nav.encodedBodySize || 0;
        set('html', htmlBytes > 0 ? fmtKb(htmlBytes) : 'cached');
        const tti = nav.domInteractive > 0 ? Math.round(nav.domInteractive) : Math.round(performance.now());
        set('tti', `${tti} ms`);
      }
      const resources = performance.getEntriesByType('resource');
      let cssBytes = 0;
      for (const r of resources) {
        if (r.name && r.name.includes('.css')) {
          cssBytes += r.transferSize || r.encodedBodySize || 0;
        }
      }
      set('css', cssBytes > 0 ? fmtKb(cssBytes) : 'cached');
      set('js', '0 KB');
      set('dom', String(document.querySelectorAll('*').length));
    };

    if (document.readyState === 'complete') {
      this._measure();
    } else {
      this._onLoad = () => this._measure();
      window.addEventListener('load', this._onLoad, { once: true });
    }
  }

  disconnectedCallback() {
    if (this._onLoad) {
      window.removeEventListener('load', this._onLoad);
    }
  }
}

if (!customElements.get('ch-page-receipt')) {
  customElements.define('ch-page-receipt', ChPageReceipt);
}
