class ChDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.dialogId;
    const dialog = this.querySelector('dialog');
    if (!id || !dialog) return;

    let lastOpener = null;

    const setState = (state) => {
      this.dataset.state = state;
      dialog.dataset.state = state;
    };

    setState(dialog.open ? 'open' : 'closed');

    document.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const opener = el?.closest(`[data-open-dialog="${CSS.escape(id)}"]`);
        if (opener) {
          event.preventDefault();
          lastOpener = opener;
          dialog.removeAttribute('data-closing');
          if (typeof dialog.showModal === 'function' && !dialog.open) {
            dialog.showModal();
            setState('open');
          }
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'click',
      (event) => {
        if (event.target === dialog) {
          window.__chCloseDialog(dialog);
          return;
        }
        const el = event.target instanceof Element ? event.target : null;
        if (el?.closest('[data-dialog-close]')) {
          window.__chCloseDialog(dialog);
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'cancel',
      (event) => {
        if (!window.__chTopExit()) {
          event.preventDefault();
          window.__chCloseDialog(dialog);
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'close',
      () => {
        dialog.removeAttribute('data-closing');
        setState('closed');
        if (lastOpener && typeof lastOpener.focus === 'function' && lastOpener.isConnected) {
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

if (!customElements.get('ch-dialog')) {
  customElements.define('ch-dialog', ChDialog);
}
