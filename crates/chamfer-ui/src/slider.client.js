class ChSlider extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const track = this.querySelector('[data-slider-track]');
    const thumb = this.querySelector('[data-slider-thumb]');
    const input = this.querySelector('[data-slider-input]');
    if (!track || !thumb) return;

    const min = Number(this.dataset.min || '0');
    const max = Number(this.dataset.max || '100');
    const step = Math.max(Number(this.dataset.step || '1'), 1e-6);
    const disabled = this.hasAttribute('data-disabled');
    let cur = Number(this.dataset.value || String(min));
    const init = cur;

    const snap = (v) => {
      const s = Math.round((v - min) / step) * step + min;
      return Math.min(max, Math.max(min, Number(s.toFixed(6))));
    };

    const apply = (v, emit) => {
      cur = snap(v);
      const pct = ((cur - min) / Math.max(max - min, 1e-6)) * 100;
      this.dataset.value = String(cur);
      this.style.setProperty('--slider-pct', `${pct.toFixed(2)}%`);
      thumb.setAttribute('aria-valuenow', String(cur));
      if (input) input.value = String(cur);
      if (emit) {
        this.dispatchEvent(new Event('input', { bubbles: true }));
        input?.dispatchEvent(new Event('input', { bubbles: true }));
        input?.dispatchEvent(new Event('change', { bubbles: true }));
      }
    };

    const fromX = (x) => {
      const r = track.getBoundingClientRect();
      return min + Math.min(1, Math.max(0, (x - r.left) / Math.max(r.width, 1))) * (max - min);
    };

    let pid = null;
    this.addEventListener('pointerdown', (e) => {
      if (disabled || (e.button !== 0 && e.pointerType === 'mouse')) return;
      pid = e.pointerId;
      this.setPointerCapture?.(pid);
      thumb.focus({ preventScroll: true });
      apply(fromX(e.clientX), true);
    }, { signal: ac.signal });

    this.addEventListener('pointermove', (e) => {
      if (e.pointerId === pid) apply(fromX(e.clientX), true);
    }, { signal: ac.signal });

    const end = (e) => { if (e.pointerId === pid) pid = null; };
    this.addEventListener('pointerup', end, { signal: ac.signal });
    this.addEventListener('pointercancel', end, { signal: ac.signal });

    thumb.addEventListener('keydown', (e) => {
      if (disabled) return;
      const d = e.key === 'ArrowRight' || e.key === 'ArrowUp' ? step
        : e.key === 'ArrowLeft' || e.key === 'ArrowDown' ? -step
        : e.key === 'PageUp' ? step * 10
        : e.key === 'PageDown' ? -step * 10 : null;
      if (d !== null) { e.preventDefault(); apply(cur + d, true); }
      else if (e.key === 'Home') { e.preventDefault(); apply(min, true); }
      else if (e.key === 'End') { e.preventDefault(); apply(max, true); }
    }, { signal: ac.signal });

    const form = this.closest('form');
    if (form) form.addEventListener('reset', () => setTimeout(() => apply(init, false), 0), { signal: ac.signal });
    apply(cur, false);
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-slider')) customElements.define('ch-slider', ChSlider);
