class ChSwitch extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const btn = this.querySelector('[role="switch"]');
    const input = this.querySelector('input[type="checkbox"]');
    if (!btn) return;

    const initChecked = btn.getAttribute('aria-checked') === 'true';

    const setChecked = (checked, emit) => {
      const state = checked ? 'checked' : 'unchecked';
      this.dataset.state = state;
      btn.dataset.state = state;
      btn.setAttribute('aria-checked', checked ? 'true' : 'false');
      const thumb = btn.querySelector('span');
      if (thumb) thumb.dataset.state = state;
      if (input) {
        input.checked = checked;
        if (emit) input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (emit) this.dispatchEvent(new CustomEvent('ch-change', { bubbles: true, detail: { checked } }));
    };

    const toggle = () => { if (!btn.disabled) setChecked(btn.getAttribute('aria-checked') !== 'true', true); };
    btn.addEventListener('click', toggle, { signal: ac.signal });
    btn.addEventListener('keydown', (e) => { if (e.key === ' ' || e.key === 'Enter') { e.preventDefault(); toggle(); } }, { signal: ac.signal });

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => setTimeout(() => setChecked(initChecked, false), 0), { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-switch')) customElements.define('ch-switch', ChSwitch);
