class ChCopy extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const btn = this.querySelector('button');
    if (!btn) return;

    const idleLabel = this.dataset.copyLabel || 'Copy';
    const copiedLabel = this.dataset.copiedLabel || 'Copied';
    let timer = null;

    btn.addEventListener(
      'click',
      async () => {
        const text = this.dataset.copyText || '';
        if (!text) return;
        try {
          if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
            await navigator.clipboard.writeText(text);
          }
          this.dataset.state = 'copied';
          btn.dataset.state = 'copied';
          btn.textContent = copiedLabel;
          if (timer) clearTimeout(timer);
          timer = setTimeout(() => {
            this.dataset.state = 'idle';
            btn.dataset.state = 'idle';
            btn.textContent = idleLabel;
          }, 1600);
        } catch {
          btn.textContent = 'Copy failed';
          if (timer) clearTimeout(timer);
          timer = setTimeout(() => {
            this.dataset.state = 'idle';
            btn.dataset.state = 'idle';
            btn.textContent = idleLabel;
          }, 1600);
        }
      },
      { signal: ac.signal }
    );

    ac.signal.addEventListener('abort', () => {
      if (timer) clearTimeout(timer);
    });
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-copy')) {
  customElements.define('ch-copy', ChCopy);
}
