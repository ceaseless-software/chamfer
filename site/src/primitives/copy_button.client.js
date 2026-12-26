class ChCopy extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    this.addEventListener(
      'click',
      async (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const btn = el?.closest('button');
        if (!btn || !this.contains(btn)) return;

        const text = this.getAttribute('data-copy-text') || '';
        if (!text) return;

        try {
          if (navigator.clipboard && navigator.clipboard.writeText) {
            await navigator.clipboard.writeText(text);
          }
          btn.textContent = 'Copied';
          btn.setAttribute('data-copied', 'true');
        } catch {
          btn.textContent = 'Select';
        }

        clearTimeout(this._timer);
        this._timer = setTimeout(() => {
          btn.textContent = 'Copy';
          btn.removeAttribute('data-copied');
        }, 1600);
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
    clearTimeout(this._timer);
  }
}

if (!customElements.get('ch-copy')) {
  customElements.define('ch-copy', ChCopy);
}
