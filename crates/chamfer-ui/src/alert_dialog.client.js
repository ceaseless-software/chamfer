class ChAlertDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.alertDialogId;
    const dialog = this.querySelector('dialog');
    if (!id || !dialog) return;

    const closeOnEscape = this.dataset.closeOnEscape !== 'false';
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
        const opener = el?.closest(`[data-open-alert-dialog="${CSS.escape(id)}"]`);
        if (opener) {
          event.preventDefault();
          lastOpener = opener;
          if (typeof dialog.showModal === 'function' && !dialog.open) {
            dialog.showModal();
            setState('open');
          }
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'cancel',
      (event) => {
        if (!closeOnEscape) {
          event.preventDefault();
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        if (el?.closest('[data-alert-cancel]') || el?.closest('[data-alert-action]')) {
          dialog.close();
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'close',
      () => {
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

if (!customElements.get('ch-alert-dialog')) {
  customElements.define('ch-alert-dialog', ChAlertDialog);
}
