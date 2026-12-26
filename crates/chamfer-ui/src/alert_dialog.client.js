let _chDisplaySupport;
window.__chTopExit =
  window.__chTopExit ||
  (() => {
    if (!window.CSS?.supports?.('overlay', 'auto')) return false;
    if (_chDisplaySupport !== undefined) return _chDisplaySupport;
    if (!window.CSS?.supports?.('transition-behavior', 'allow-discrete') || !document.body) {
      return false;
    }
    const probe = document.createElement('div');
    probe.style.cssText = 'transition: display 1s allow-discrete !important; display: block;';
    document.body.appendChild(probe);
    getComputedStyle(probe).display;
    probe.style.display = 'none';
    _chDisplaySupport = getComputedStyle(probe).display === 'block';
    probe.remove();
    return _chDisplaySupport;
  });

window.__chCloseDialog =
  window.__chCloseDialog ||
  (async (dialog) => {
    if (!dialog.open) return;
    if (!window.__chTopExit()) {
      dialog.setAttribute('data-closing', '');
      const anims = dialog.getAnimations ? dialog.getAnimations({ subtree: true }) : [];
      if (anims.length > 0) {
        await Promise.race([
          Promise.allSettled(anims.map((a) => a.finished)),
          new Promise((r) => setTimeout(r, 500)),
        ]);
      }
      if (!dialog.hasAttribute('data-closing')) return;
      dialog.removeAttribute('data-closing');
    }
    if (dialog.open) dialog.close();
  });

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
      'cancel',
      (event) => {
        if (!closeOnEscape) {
          event.preventDefault();
          return;
        }
        if (!window.__chTopExit()) {
          event.preventDefault();
          window.__chCloseDialog(dialog);
        }
      },
      { signal: ac.signal }
    );

    dialog.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        if (el?.closest('[data-alert-cancel]') || el?.closest('[data-alert-action]')) {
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

if (!customElements.get('ch-alert-dialog')) {
  customElements.define('ch-alert-dialog', ChAlertDialog);
}
