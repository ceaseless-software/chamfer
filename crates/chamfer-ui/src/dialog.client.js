class ChDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.dialogId;
    const d = this.querySelector('dialog');
    if (!id || !d) return;

    const C = window.__ch;
    const modal = this.dataset.modal !== 'false';
    let opener = null;
    let downOut = false;
    let locked = false;
    const set = (s) => { this.dataset.state = s; d.dataset.state = s; };
    set(d.open ? 'open' : 'closed');
    if (modal) C.scrollLock.overscroll(d, ac.signal);

    const onOpen = () => {
      set('open');
      if (modal && !locked) { C.scrollLock.acquire(); locked = true; }
      if (!C.dialogs.includes(d)) C.dialogs.push(d);
      C.syncNestedDialogs();
      C.layers.push({ el: d, isDialog: true, closeOnEsc: true, closeOnOutside: false, onDismiss: () => C.closeDialog(d) });
    };

    const onClosed = () => {
      C.layers.pop(d);
      const idx = C.dialogs.indexOf(d);
      if (idx >= 0) C.dialogs.splice(idx, 1);
      C.syncNestedDialogs();
      if (locked) { C.scrollLock.release(); locked = false; }
      d.returnValue = '';
      d.removeAttribute('data-closing');
      set('closed');
      if (opener?.isConnected && opener.focus) opener.focus();
    };

    document.addEventListener('click', (e) => {
      const btn = e.target instanceof Element ? e.target.closest(`[data-open-dialog="${CSS.escape(id)}"]`) : null;
      if (!btn) return;
      e.preventDefault();
      opener = btn;
      d.removeAttribute('data-closing');
      if (modal && typeof d.showModal === 'function' && !d.open) { d.showModal(); onOpen(); }
      else if (!modal && !d.open) { d.show(); onOpen(); }
    }, { signal: ac.signal });

    d.addEventListener('pointerdown', (e) => {
      downOut = C.layers.isTop(d) && C.isOutside(e, d);
    }, { signal: ac.signal });

    d.addEventListener('pointerup', (e) => {
      if (downOut && C.layers.isTop(d) && C.isOutside(e, d)) C.closeDialog(d);
      downOut = false;
    }, { signal: ac.signal });

    d.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target : null;
      if (el?.closest('[data-dialog-close]')) C.closeDialog(d);
    }, { signal: ac.signal });

    d.addEventListener('cancel', (e) => {
      if (!C.layers.isTop(d)) { e.preventDefault(); return; }
      if (!C.topExit()) { e.preventDefault(); C.closeDialog(d); }
    }, { signal: ac.signal });

    d.addEventListener('close', onClosed, { signal: ac.signal });
    ac.signal.addEventListener('abort', () => { if (locked) { C.scrollLock.release(); locked = false; } C.layers.pop(d); });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-dialog')) customElements.define('ch-dialog', ChDialog);
