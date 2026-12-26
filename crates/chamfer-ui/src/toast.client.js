class ChToastRegion extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const C = window.__ch;
    const LIMIT = 3;
    const GAP = 10;
    const SWIPE = 40;
    const region = this;
    let expanded = false;
    let lastOpener = null;

    const toasts = () => Array.from(region.querySelectorAll('[data-toast]:not([data-closing])'));

    const syncTopLayer = () => {
      if (!C.popSup || !region.hasAttribute('popover')) return;
      const any = region.querySelectorAll('[data-toast]').length > 0;
      try {
        if (any && !region.matches(':popover-open')) region.showPopover();
        else if (!any && region.matches(':popover-open')) region.hidePopover();
      } catch {}
    };

    const layout = () => {
      const list = toasts();
      const n = list.length;
      let offset = 0;
      region.toggleAttribute('data-expanded', expanded && n > 1);
      for (let i = 0; i < n; i++) {
        const el = list[n - 1 - i];
        const h = el.offsetHeight || 64;
        el.style.setProperty('--toast-index', String(i));
        el.style.setProperty('--toast-height', `${h}px`);
        el.style.setProperty('--toast-offset-y', `${offset}px`);
        el.toggleAttribute('data-expanded', expanded);
        el.toggleAttribute('data-limited', i >= LIMIT);
        offset += h + GAP;
      }
      syncTopLayer();
    };

    const dismiss = async (toast, restoreFocus) => {
      if (!toast || !toast.isConnected || toast.hasAttribute('data-closing')) return;
      const hadFocus = toast.contains(document.activeElement);
      toast.dataset.state = 'closed';
      toast.setAttribute('data-closing', '');
      layout();
      const anims = toast.getAnimations ? toast.getAnimations() : [];
      if (anims.length) await Promise.race([Promise.allSettled(anims.map((a) => a.finished)), new Promise((r) => setTimeout(r, 380))]);
      toast.remove();
      layout();
      if (restoreFocus && hadFocus) {
        const rem = toasts();
        const nextBtn = rem.length ? rem[rem.length - 1].querySelector('[data-toast-close]') : lastOpener;
        if (nextBtn?.isConnected && nextBtn.focus) nextBtn.focus();
      }
    };

    const attachSwipe = (toast, pause, start) => {
      let pid = null, sx = 0, sy = 0, dx = 0, dy = 0, dir = null;
      toast.addEventListener('pointerdown', (e) => {
        if (e.button !== 0 && e.pointerType === 'mouse') return;
        if (e.target instanceof Element && e.target.closest('button,a,input')) return;
        pid = e.pointerId;
        sx = e.clientX;
        sy = e.clientY;
        dx = 0;
        dy = 0;
        dir = null;
        pause();
        toast.setPointerCapture?.(pid);
        toast.setAttribute('data-swiping', '');
      }, { signal: ac.signal });

      toast.addEventListener('pointermove', (e) => {
        if (e.pointerId !== pid) return;
        const rx = e.clientX - sx, ry = e.clientY - sy;
        dx = rx >= 0 ? rx : rx * 0.25;
        dy = ry >= 0 ? ry : ry * 0.25;
        dir = Math.abs(rx) >= Math.abs(ry) ? (rx >= 0 ? 'right' : 'left') : (ry >= 0 ? 'down' : 'up');
        toast.dataset.swipeDirection = dir;
        toast.style.setProperty('--toast-swipe-movement-x', `${Math.round(dx)}px`);
        toast.style.setProperty('--toast-swipe-movement-y', `${Math.round(dy)}px`);
      }, { signal: ac.signal });

      const finish = (e) => {
        if (e.pointerId !== pid) return;
        pid = null;
        toast.removeAttribute('data-swiping');
        if (dx >= SWIPE || dy >= SWIPE) {
          toast.dataset.swipeDirection = dx >= dy ? 'right' : 'down';
          dismiss(toast, false);
        } else {
          toast.removeAttribute('data-swipe-direction');
          toast.style.setProperty('--toast-swipe-movement-x', '0px');
          toast.style.setProperty('--toast-swipe-movement-y', '0px');
          start();
        }
      };
      toast.addEventListener('pointerup', finish, { signal: ac.signal });
      toast.addEventListener('pointercancel', finish, { signal: ac.signal });
    };

    const attachToast = (toast, durationMs) => {
      let timer = null;
      const start = () => {
        if (durationMs > 0 && !document.hidden && !C.layers.hasModal()) {
          if (timer) clearTimeout(timer);
          timer = setTimeout(() => dismiss(toast, false), durationMs);
        }
      };
      const pause = () => { if (timer) { clearTimeout(timer); timer = null; } };
      const closeBtn = toast.querySelector('[data-toast-close]');
      if (closeBtn) closeBtn.addEventListener('click', () => { pause(); dismiss(toast, true); }, { signal: ac.signal });
      toast.addEventListener('pointerenter', pause, { signal: ac.signal });
      toast.addEventListener('pointerleave', start, { signal: ac.signal });
      toast.addEventListener('focusin', pause, { signal: ac.signal });
      toast.addEventListener('focusout', start, { signal: ac.signal });
      document.addEventListener('visibilitychange', () => { if (document.hidden) pause(); else if (toast.isConnected && !toast.hasAttribute('data-closing')) start(); }, { signal: ac.signal });
      attachSwipe(toast, pause, start);
      start();
    };

    region.addEventListener('pointerenter', () => { expanded = true; layout(); }, { signal: ac.signal });
    region.addEventListener('pointerleave', () => { if (!region.contains(document.activeElement)) { expanded = false; layout(); } }, { signal: ac.signal });
    region.addEventListener('focusin', () => { expanded = true; layout(); }, { signal: ac.signal });
    region.addEventListener('focusout', () => { setTimeout(() => { if (!region.contains(document.activeElement)) { expanded = false; layout(); } }, 0); }, { signal: ac.signal });

    for (const existing of region.querySelectorAll('[data-toast]')) attachToast(existing, 0);
    layout();

    document.addEventListener('click', (event) => {
      const el = event.target instanceof Element ? event.target : null;
      const trigger = el?.closest('[data-toast-trigger]');
      if (!trigger) return;
      lastOpener = trigger;
      const detail = {
        title: trigger.getAttribute('data-toast-title') || 'Notification',
        description: trigger.getAttribute('data-toast-description') || '',
        tone: trigger.getAttribute('data-toast-tone') || 'info',
        actionLabel: trigger.getAttribute('data-toast-action-label') || '',
      };
      const dur = trigger.getAttribute('data-toast-duration');
      if (dur !== null && dur !== '') {
        const parsed = Number(dur);
        if (!Number.isNaN(parsed)) detail.durationMs = parsed;
      }
      window.dispatchEvent(new CustomEvent('ch-toast', { detail }));
    }, { signal: ac.signal });

    window.addEventListener('ch-toast', (event) => {
      const d = event.detail || {};
      const toast = document.createElement('div');
      toast.role=d.tone==='danger'?'alert':'status';
      toast.dataset.toast='';
      toast.dataset.state='open';
      toast.dataset.tone=d.tone||'info';
      toast.style.setProperty('--toast-swipe-movement-x','0px');
      toast.style.setProperty('--toast-swipe-movement-y','0px');
      if (region.dataset.toastClass) toast.className = region.dataset.toastClass;

      const body = document.createElement('div');
      body.dataset.toastBody = '';
      const title = document.createElement('strong');
      title.dataset.toastTitle = '';
      title.textContent = d.title || 'Notification';
      body.appendChild(title);
      if (d.description) {
        const desc = document.createElement('p');
        desc.dataset.toastDescription = '';
        desc.textContent = d.description;
        body.appendChild(desc);
      }
      if (d.actionLabel) {
        const act = document.createElement('button');
        act.type = 'button';
        act.dataset.toastAction = '';
        act.textContent = d.actionLabel;
        act.addEventListener('click', () => {
          window.dispatchEvent(new CustomEvent('ch-toast-action', { detail: d }));
          dismiss(toast, false);
        }, { signal: ac.signal });
        body.appendChild(act);
      }

      const closeBtn = document.createElement('button');
      closeBtn.type = 'button';
      closeBtn.dataset.toastClose = '';
      closeBtn.setAttribute('aria-label', 'Dismiss notification');
      closeBtn.textContent = '×';
      if (region.dataset.closeClass) closeBtn.className = region.dataset.closeClass;

      toast.appendChild(body);
      toast.appendChild(closeBtn);
      region.appendChild(toast);
      layout();
      if (typeof document.ariaNotify === 'function') {
        const msg = d.description ? `${d.title}. ${d.description}` : String(d.title || 'Notification');
        document.ariaNotify(d.actionLabel ? `${msg}. Actions available` : msg);
      }
      attachToast(toast, typeof d.durationMs === 'number' ? d.durationMs : 4500);
    }, { signal: ac.signal });
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-toast-region')) customElements.define('ch-toast-region', ChToastRegion);
