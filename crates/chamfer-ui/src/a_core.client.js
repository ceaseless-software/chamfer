if (!window.__ch) {
  let _disp;
  let _lockN = 0;
  let _restore = null;
  const _stack = [];
  const _dialogs = [];
  const _popSup = Object.hasOwn(HTMLElement.prototype, 'popover');
  const _mods = new Set(['Shift', 'Control', 'Alt', 'Meta']);

  const topExit = () => {
    if (!CSS?.supports?.('overlay', 'auto')) return false;
    if (_disp !== undefined) return _disp;
    if (!CSS?.supports?.('transition-behavior', 'allow-discrete') || !document.body) return false;
    const p = document.createElement('div');
    p.style.cssText = 'transition:display 1s allow-discrete !important;display:block;';
    document.body.appendChild(p);
    getComputedStyle(p).display;
    p.style.display = 'none';
    _disp = getComputedStyle(p).display === 'block';
    p.remove();
    return _disp;
  };

  const C = {
    popSup: _popSup,
    modality: 'pointer',
    activeTip: null,
    tipClosedAt: 0,
    topExit,
    dialogs: _dialogs,

    async hide(el, ms = 420) {
      if (!el || el.hidden) return;
      el.setAttribute('data-closing', '');
      const a = el.getAnimations ? el.getAnimations() : [];
      if (a.length) await Promise.race([Promise.allSettled(a.map((x) => x.finished)), new Promise((r) => setTimeout(r, ms))]);
      if (!el.hasAttribute('data-closing')) return;
      el.removeAttribute('data-closing');
      if (_popSup && el.hasAttribute('popover')) {
        try { if (el.matches(':popover-open')) el.hidePopover(); } catch {}
      }
      el.hidden = true;
    },

    isOutside(e, el) {
      const r = el.getBoundingClientRect();
      return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
    },

    async closeDialog(d) {
      if (!d.open) return;
      if (!topExit()) {
        d.setAttribute('data-closing', '');
        const a = d.getAnimations ? d.getAnimations({ subtree: true }) : [];
        if (a.length) await Promise.race([Promise.allSettled(a.map((x) => x.finished)), new Promise((r) => setTimeout(r, 480))]);
        if (!d.hasAttribute('data-closing')) return;
        d.removeAttribute('data-closing');
      }
      if (d.open) d.close();
    },

    syncNestedDialogs() {
      const n = _dialogs.length;
      for (let i = 0; i < n; i++) {
        const d = _dialogs[i];
        const above = n - 1 - i;
        d.style.setProperty('--nested-dialogs', String(above));
        if (i > 0) d.setAttribute('data-nested', ''); else d.removeAttribute('data-nested');
        if (above > 0) d.setAttribute('data-nested-dialog-open', ''); else d.removeAttribute('data-nested-dialog-open');
      }
    },

    layers: {
      push(entry) {
        this.pop(entry.el);
        _stack.push(entry);
      },
      pop(el) {
        for (let i = _stack.length - 1; i >= 0; i--) {
          if (_stack[i].el === el) _stack.splice(i, 1);
        }
      },
      top() { return _stack[_stack.length - 1] || null; },
      isTop(el) { return !!_stack.length && _stack[_stack.length - 1].el === el; },
      hasModal() { return _dialogs.length > 0; },
    },

    scrollLock: {
      acquire() {
        _lockN++;
        if (_lockN > 1 || _restore) return;
        const html = document.documentElement;
        const body = document.body;
        const prev = { ho: html.style.overflow, hg: html.style.scrollbarGutter, bo: body.style.overflow, bp: body.style.paddingRight };
        const sw = Math.max(0, innerWidth - html.clientWidth);
        const alreadyStable = getComputedStyle(html).scrollbarGutter.includes('stable');
        if (alreadyStable) {
          html.style.overflow = 'hidden';
        } else {
          if (sw > 0) body.style.paddingRight = `${(parseFloat(getComputedStyle(body).paddingRight) || 0) + sw}px`;
          html.style.overflow = 'hidden';
          body.style.overflow = 'hidden';
        }
        html.setAttribute('data-ch-scroll-locked', '');
        _restore = () => {
          html.style.overflow = prev.ho;
          html.style.scrollbarGutter = prev.hg;
          body.style.overflow = prev.bo;
          body.style.paddingRight = prev.bp;
          html.removeAttribute('data-ch-scroll-locked');
        };
      },
      release() {
        _lockN = Math.max(0, _lockN - 1);
        if (_lockN === 0 && _restore) { _restore(); _restore = null; }
      },
      overscroll(d, signal) {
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
        d.addEventListener('touchmove', (e) => { const ny = e.touches[0]?.clientY || ty; guard(e, ty - ny); ty = ny; }, { passive: false, signal });
      },
    },

    float: {
      position(host, trigger, panel, opts = {}) {
        const pref = opts.side || 'bottom';
        const align = opts.align || 'start';
        const off = opts.offset ?? 6;
        const pad = 8;
        const tr = trigger.getBoundingClientRect();
        panel.style.setProperty('--anchor-width', `${tr.width}px`);
        panel.style.setProperty('--anchor-height', `${tr.height}px`);
        panel.style.position = 'fixed';
        panel.style.inset = 'auto';
        panel.style.margin = '0';
        const pw = panel.offsetWidth || 180;
        const ph = panel.offsetHeight || 120;
        const vw = innerWidth, vh = innerHeight;
        let side = pref;
        if (pref === 'bottom' && tr.bottom + off + ph + pad > vh && tr.top - off - pad > ph) side = 'top';
        else if (pref === 'top' && tr.top - off - ph - pad < 0 && vh - tr.bottom - off - pad > ph) side = 'bottom';
        else if (pref === 'right' && tr.right + off + pw + pad > vw && tr.left - off - pad > pw) side = 'left';
        else if (pref === 'left' && tr.left - off - pw - pad < 0 && vw - tr.right - off - pad > pw) side = 'right';
        let x = 0, y = 0, avW = vw - pad * 2, avH = vh - pad * 2;
        if (side === 'bottom' || side === 'top') {
          y = side === 'bottom' ? tr.bottom + off : tr.top - ph - off;
          avH = side === 'bottom' ? Math.max(80, vh - tr.bottom - off - pad) : Math.max(80, tr.top - off - pad);
          x = align === 'center' ? tr.left + tr.width / 2 - pw / 2 : align === 'end' ? tr.right - pw : tr.left;
          x = Math.min(Math.max(pad, x), Math.max(pad, vw - pw - pad));
          y = Math.min(Math.max(pad, y), Math.max(pad, vh - ph - pad));
        } else {
          x = side === 'right' ? tr.right + off : tr.left - pw - off;
          avW = side === 'right' ? Math.max(80, vw - tr.right - off - pad) : Math.max(80, tr.left - off - pad);
          y = align === 'center' ? tr.top + tr.height / 2 - ph / 2 : align === 'end' ? tr.bottom - ph : tr.top;
          y = Math.min(Math.max(pad, y), Math.max(pad, vh - ph - pad));
          x = Math.min(Math.max(pad, x), Math.max(pad, vw - pw - pad));
        }
        const ox = Math.round(tr.left + tr.width / 2 - x);
        const oy = Math.round(tr.top + tr.height / 2 - y);
        panel.style.left = `${Math.round(x)}px`;
        panel.style.top = `${Math.round(y)}px`;
        panel.style.setProperty('--available-width', `${Math.round(avW)}px`);
        panel.style.setProperty('--available-height', `${Math.round(avH)}px`);
        panel.style.setProperty('--transform-origin', `${ox}px ${oy}px`);
        host.dataset.side = side;
        host.dataset.align = align;
        panel.dataset.side = side;
        panel.dataset.align = align;
      },
      show(host, trigger, panel, opts) {
        panel.removeAttribute('data-closing');
        panel.hidden = false;
        if (_popSup && panel.hasAttribute('popover')) {
          try { if (!panel.matches(':popover-open')) panel.showPopover(); } catch {}
        }
        this.position(host, trigger, panel, opts);
      },
      watch(isOpen, onMove, signal) {
        const h = () => { if (isOpen()) onMove(); };
        addEventListener('scroll', h, { capture: true, passive: true, signal });
        addEventListener('resize', h, { signal });
      },
    },

    roving(items, cur, key, opts = {}) {
      if (!items.length) return null;
      const i = items.indexOf(cur);
      const vert = !!opts.vertical;
      const rtl = !vert && !!opts.rtl;
      const nextK = vert ? 'ArrowDown' : rtl ? 'ArrowLeft' : 'ArrowRight';
      const prevK = vert ? 'ArrowUp' : rtl ? 'ArrowRight' : 'ArrowLeft';
      if (key === nextK) return items[(i + 1) % items.length];
      if (key === prevK) return items[(i - 1 + items.length) % items.length];
      if (key === 'Home') return items[0];
      if (key === 'End') return items[items.length - 1];
      return null;
    },
  };

  document.addEventListener('pointerdown', (e) => {
    C.modality = 'pointer';
    const top = C.layers.top();
    if (!top || !top.closeOnOutside) return;
    if (top.branch && top.branch.contains(e.target)) return;
    if (top.el.contains(e.target)) return;
    top.onDismiss('outside');
  }, true);

  document.addEventListener('focusin', (e) => {
    const top = C.layers.top();
    if (!top || !top.closeOnOutside || top.isDialog) return;
    if (top.branch && top.branch.contains(e.target)) return;
    if (top.el.contains(e.target)) return;
    top.onDismiss('focus-outside');
  }, true);

  document.addEventListener('keydown', (e) => {
    if (!_mods.has(e.key)) C.modality = 'keyboard';
    if (e.key !== 'Escape') return;
    const top = C.layers.top();
    if (!top || top.isDialog) return;
    if (top.closeOnEsc === false) return;
    e.preventDefault();
    e.stopPropagation();
    top.onDismiss('escape');
  }, true);

  window.__ch = C;
}
