let _chDisp;
window.__chTopExit = window.__chTopExit || (() => {
  if (!window.CSS?.supports?.('overlay', 'auto')) return false;
  if (_chDisp !== undefined) return _chDisp;
  if (!window.CSS?.supports?.('transition-behavior', 'allow-discrete') || !document.body) return false;
  const p = document.createElement('div');
  p.style.cssText = 'transition: display 1s allow-discrete !important; display: block;';
  document.body.appendChild(p);
  getComputedStyle(p).display;
  p.style.display = 'none';
  _chDisp = getComputedStyle(p).display === 'block';
  p.remove();
  return _chDisp;
});

window.__chCloseDialog = window.__chCloseDialog || (async (d) => {
  if (!d.open) return;
  if (!window.__chTopExit()) {
    d.setAttribute('data-closing', '');
    const a = d.getAnimations ? d.getAnimations({ subtree: true }) : [];
    if (a.length) await Promise.race([Promise.allSettled(a.map((x) => x.finished)), new Promise((r) => setTimeout(r, 500))]);
    if (!d.hasAttribute('data-closing')) return;
    d.removeAttribute('data-closing');
  }
  if (d.open) d.close();
});

window.__chIsOutside = window.__chIsOutside || ((e, d) => {
  const r = d.getBoundingClientRect();
  return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
});

window.__chLockScroll = window.__chLockScroll || ((d, signal) => {
  const guard = (e, dy) => {
    if (!d.open) return;
    let el = e.target instanceof Element ? e.target : null;
    while (el && el !== d && el !== document.body) {
      const oy = getComputedStyle(el).overflowY;
      if ((oy === 'auto' || oy === 'scroll') && el.scrollHeight > el.clientHeight) {
        const atTop = el.scrollTop <= 0 && dy < 0;
        const atBot = el.scrollTop + el.clientHeight >= el.scrollHeight - 1 && dy > 0;
        if (!atTop && !atBot) return;
      }
      el = el.parentElement;
    }
    if (d.scrollHeight > d.clientHeight && d.contains(e.target)) {
      const atTop = d.scrollTop <= 0 && dy < 0;
      const atBot = d.scrollTop + d.clientHeight >= d.scrollHeight - 1 && dy > 0;
      if (!atTop && !atBot) return;
    }
    if (e.cancelable) e.preventDefault();
  };
  let ty = 0;
  d.addEventListener('wheel', (e) => guard(e, e.deltaY), { passive: false, signal });
  d.addEventListener('touchstart', (e) => { ty = e.touches[0]?.clientY || 0; }, { passive: true, signal });
  d.addEventListener('touchmove', (e) => {
    const ny = e.touches[0]?.clientY || ty;
    guard(e, ty - ny);
    ty = ny;
  }, { passive: false, signal });
});

class ChAlertDialog extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const id = this.dataset.alertDialogId;
    const d = this.querySelector('dialog');
    if (!id || !d) return;

    const closeOnEsc = this.dataset.closeOnEscape !== 'false';
    let opener = null;
    const set = (s) => { this.dataset.state = s; d.dataset.state = s; };
    set(d.open ? 'open' : 'closed');
    window.__chLockScroll(d, ac.signal);

    document.addEventListener('click', (e) => {
      const btn = e.target instanceof Element ? e.target.closest(`[data-open-alert-dialog="${CSS.escape(id)}"]`) : null;
      if (!btn) return;
      e.preventDefault();
      opener = btn;
      d.removeAttribute('data-closing');
      if (typeof d.showModal === 'function' && !d.open) { d.showModal(); set('open'); }
    }, { signal: ac.signal });

    d.addEventListener('cancel', (e) => {
      if (!closeOnEsc) { e.preventDefault(); return; }
      if (!window.__chTopExit()) { e.preventDefault(); window.__chCloseDialog(d); }
    }, { signal: ac.signal });

    d.addEventListener('click', (e) => {
      const el = e.target instanceof Element ? e.target : null;
      if (el?.closest('[data-alert-cancel]') || el?.closest('[data-alert-action]')) window.__chCloseDialog(d);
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

if (!customElements.get('ch-alert-dialog')) customElements.define('ch-alert-dialog', ChAlertDialog);
