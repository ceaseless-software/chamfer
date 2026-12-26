class ChAlertDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.alertDialogId;
    const d = this.querySelector('dialog');
    if (!id || !d) return;

    const C = window.__ch;
    const closeOnEsc = this.dataset.closeOnEscape !== 'false';
    let opener = null;
    let locked = false;
    const set = (s) => { this.dataset.state = s; d.dataset.state = s; };
    set(d.open ? 'open' : 'closed');
    C.scrollLock.overscroll(d, ac.signal);

    document.addEventListener('click', (e) => {
      const btn = e.target instanceof Element ? e.target.closest(`[data-open-alert-dialog="${CSS.escape(id)}"]`) : null;
      if (!btn) return;
      e.preventDefault();
      opener = btn;
      d.removeAttribute('data-closing');
      if (typeof d.showModal === 'function' && !d.open) {
        d.showModal();
        set('open');
        if (!locked) { C.scrollLock.acquire(); locked = true; }
        if (!C.dialogs.includes(d)) C.dialogs.push(d);
        C.syncNestedDialogs();
        C.layers.push({ el: d, isDialog: true, closeOnEsc, closeOnOutside: false, onDismiss: () => C.closeDialog(d) });
      }
    }, { signal: ac.signal });

    d.addEventListener('cancel', (e) => {
      if (!C.layers.isTop(d) || !closeOnEsc) { e.preventDefault(); return; }
      if (!C.topExit()) { e.preventDefault(); C.closeDialog(d); }
    }, { signal: ac.signal });

    d.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target : null;
      if (el?.closest('[data-alert-cancel]') || el?.closest('[data-alert-action]')) C.closeDialog(d);
    }, { signal: ac.signal });

    d.addEventListener('close', () => {
      C.layers.pop(d);
      const idx = C.dialogs.indexOf(d);
      if (idx >= 0) C.dialogs.splice(idx, 1);
      C.syncNestedDialogs();
      if (locked) { C.scrollLock.release(); locked = false; }
      d.returnValue = '';
      d.removeAttribute('data-closing');
      set('closed');
      if (opener?.isConnected && opener.focus) opener.focus();
    }, { signal: ac.signal });
    ac.signal.addEventListener('abort', () => { if (locked) { C.scrollLock.release(); locked = false; } C.layers.pop(d); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-alert-dialog')) customElements.define('ch-alert-dialog', ChAlertDialog);
