class ChDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.dialogId;
    const d = this.querySelector('dialog');
    if (!id || !d) return;

    let opener = null;
    let downOut = false;
    const set = (s) => { this.dataset.state = s; d.dataset.state = s; };
    set(d.open ? 'open' : 'closed');
    window.__chLockScroll(d, ac.signal);

    document.addEventListener('click', (e) => {
      const btn = e.target instanceof Element ? e.target.closest(`[data-open-dialog="${CSS.escape(id)}"]`) : null;
      if (!btn) return;
      e.preventDefault();
      opener = btn;
      d.removeAttribute('data-closing');
      if (typeof d.showModal === 'function' && !d.open) { d.showModal(); set('open'); }
    }, { signal: ac.signal });

    d.addEventListener('pointerdown', (e) => {
      downOut = window.__chIsOutside(e, d);
    }, { signal: ac.signal });

    d.addEventListener('pointerup', (e) => {
      if (downOut && window.__chIsOutside(e, d)) window.__chCloseDialog(d);
      downOut = false;
    }, { signal: ac.signal });

    d.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target : null;
      if (el?.closest('[data-dialog-close]')) window.__chCloseDialog(d);
    }, { signal: ac.signal });

    d.addEventListener('cancel', (e) => {
      if (!window.__chTopExit()) { e.preventDefault(); window.__chCloseDialog(d); }
    }, { signal: ac.signal });

    d.addEventListener('close', () => {
      d.returnValue = '';
      d.removeAttribute('data-closing');
      set('closed');
      if (opener?.isConnected && opener.focus) opener.focus();
    }, { signal: ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-dialog')) customElements.define('ch-dialog', ChDialog);
