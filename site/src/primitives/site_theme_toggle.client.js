class ChSiteThemeToggle extends HTMLElement {
  connectedCallback() {
    this._btn = this.querySelector('[data-theme-toggle]');
    if (!this._btn) return;
    this._onClick = () => this._toggle();
    this._onStorage = (e) => {
      if (e.key === 'color-scheme' || e.key === null) {
        this._applyMeta(e.newValue);
      }
    };
    this._btn.addEventListener('click', this._onClick);
    window.addEventListener('storage', this._onStorage);
  }

  disconnectedCallback() {
    if (this._btn && this._onClick) {
      this._btn.removeEventListener('click', this._onClick);
    }
    if (this._onStorage) {
      window.removeEventListener('storage', this._onStorage);
    }
  }

  _meta() {
    return document.querySelector('meta[name="color-scheme"]');
  }

  _systemScheme() {
    return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches
      ? 'dark'
      : 'light';
  }

  _renderedScheme() {
    const meta = this._meta();
    const content = meta ? meta.content : 'light dark';
    if (content === 'dark' || content === 'light') return content;
    return this._systemScheme();
  }

  _applyMeta(value) {
    const meta = this._meta();
    if (!meta) return;
    meta.content = value === 'light' || value === 'dark' ? value : 'light dark';
  }

  _toggle() {
    const target = this._renderedScheme() === 'dark' ? 'light' : 'dark';
    const sys = this._systemScheme();
    if (target !== sys) {
      try {
        localStorage.setItem('color-scheme', target);
      } catch (_) {}
      this._applyMeta(target);
    } else {
      try {
        localStorage.removeItem('color-scheme');
      } catch (_) {}
      this._applyMeta(null);
    }
  }
}

if (!customElements.get('ch-site-theme-toggle')) {
  customElements.define('ch-site-theme-toggle', ChSiteThemeToggle);
}
