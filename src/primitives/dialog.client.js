class CkDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.dialogId;
    const dialog = this.querySelector('dialog');
    if (!id || !dialog) return;

    let lastOpener = null;

    document.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const opener = el?.closest(`[data-open-dialog="${CSS.escape(id)}"]`);
        if (opener) {
          event.preventDefault();
          lastOpener = opener;
          if (typeof dialog.showModal === 'function' && !dialog.open) {
            dialog.showModal();
          }
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        if (event.target === dialog || el?.closest('[data-dialog-close]')) {
          dialog.close();
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'close',
      () => {
        if (lastOpener instanceof HTMLElement) {
          lastOpener.focus();
        }
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ck-dialog')) {
  customElements.define('ck-dialog', CkDialog);
}
