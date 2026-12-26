class ChToastRegion extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const dismiss = async (toast) => {
      if (!toast || !toast.isConnected || toast.hasAttribute('data-closing')) return;
      toast.dataset.state = 'closed';
      toast.setAttribute('data-closing', '');
      const anims = toast.getAnimations ? toast.getAnimations() : [];
      if (anims.length > 0) {
        await Promise.race([
          Promise.allSettled(anims.map((a) => a.finished)),
          new Promise((r) => setTimeout(r, 400)),
        ]);
      }
      toast.remove();
    };

    const attachToast = (toast, durationMs) => {
      let timer = null;
      const start = () => {
        if (durationMs > 0 && !document.hidden) {
          if (timer) clearTimeout(timer);
          timer = setTimeout(() => dismiss(toast), durationMs);
        }
      };
      const pause = () => {
        if (timer) {
          clearTimeout(timer);
          timer = null;
        }
      };

      const closeBtn = toast.querySelector('[data-toast-close]');
      if (closeBtn) {
        closeBtn.addEventListener(
          'click',
          () => {
            pause();
            dismiss(toast);
          },
          { signal: ac.signal }
        );
      }
      toast.addEventListener('pointerenter', pause, { signal: ac.signal });
      toast.addEventListener('pointerleave', start, { signal: ac.signal });
      toast.addEventListener('focusin', pause, { signal: ac.signal });
      toast.addEventListener('focusout', start, { signal: ac.signal });
      document.addEventListener(
        'visibilitychange',
        () => {
          if (document.hidden) {
            pause();
          } else if (toast.isConnected && !toast.hasAttribute('data-closing')) {
            start();
          }
        },
        { signal: ac.signal }
      );
      start();
    };

    for (const existing of this.querySelectorAll('[data-toast]')) {
      attachToast(existing, 0);
    }

    document.addEventListener(
      'click',
      (event) => {
        const el = event.target instanceof Element ? event.target : null;
        const trigger = el?.closest('[data-toast-trigger]');
        if (!trigger) return;
        const detail = {
          title: trigger.getAttribute('data-toast-title') || 'Notification',
          description: trigger.getAttribute('data-toast-description') || '',
          tone: trigger.getAttribute('data-toast-tone') || 'info',
        };
        const dur = trigger.getAttribute('data-toast-duration');
        if (dur !== null && dur !== '') {
          const parsed = Number(dur);
          if (!Number.isNaN(parsed)) detail.durationMs = parsed;
        }
        window.dispatchEvent(new CustomEvent('ch-toast', { detail }));
      },
      { signal: ac.signal }
    );

    window.addEventListener(
      'ch-toast',
      (event) => {
        const detail = event.detail || {};
        const toast = document.createElement('div');
        toast.dataset.toast = '';
        toast.dataset.state = 'open';
        toast.dataset.tone = detail.tone || 'info';
        if (this.dataset.toastClass) toast.className = this.dataset.toastClass;

        const body = document.createElement('div');
        body.dataset.toastBody = '';
        const title = document.createElement('strong');
        title.dataset.toastTitle = '';
        title.textContent = detail.title || 'Notification';
        body.appendChild(title);

        if (detail.description) {
          const desc = document.createElement('p');
          desc.dataset.toastDescription = '';
          desc.textContent = detail.description;
          body.appendChild(desc);
        }

        const closeBtn = document.createElement('button');
        closeBtn.type = 'button';
        closeBtn.dataset.toastClose = '';
        closeBtn.setAttribute('aria-label', 'Dismiss notification');
        closeBtn.textContent = '×';
        if (this.dataset.closeClass) closeBtn.className = this.dataset.closeClass;

        toast.appendChild(body);
        toast.appendChild(closeBtn);
        this.appendChild(toast);

        const duration = typeof detail.durationMs === 'number' ? detail.durationMs : 4500;
        attachToast(toast, duration);
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-toast-region')) {
  customElements.define('ch-toast-region', ChToastRegion);
}
