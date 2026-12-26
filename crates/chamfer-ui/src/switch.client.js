class ChSwitch extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const btn = this.querySelector('[role="switch"]');
    const input = this.querySelector('input[type="checkbox"]');
    if (!btn) return;

    const setChecked = (checked) => {
      const state = checked ? 'checked' : 'unchecked';
      this.dataset.state = state;
      btn.dataset.state = state;
      btn.setAttribute('aria-checked', checked ? 'true' : 'false');
      const thumb = btn.querySelector('span');
      if (thumb) thumb.dataset.state = state;
      if (input) {
        input.checked = checked;
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      this.dispatchEvent(new CustomEvent('ch-change', { bubbles: true, detail: { checked } }));
    };

    const toggle = () => {
      if (btn.disabled) return;
      const next = btn.getAttribute('aria-checked') !== 'true';
      setChecked(next);
    };

    btn.addEventListener('click', toggle, { signal: ac.signal });
    btn.addEventListener(
      'keydown',
      (event) => {
        if (event.key === ' ' || event.key === 'Enter') {
          event.preventDefault();
          toggle();
        }
      },
      { signal: ac.signal }
    );
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-switch')) {
  customElements.define('ch-switch', ChSwitch);
}
