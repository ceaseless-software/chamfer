class ChRadioGroup extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const input = this.querySelector('[data-radio-input]');
    const radios = Array.from(this.querySelectorAll('[role="radio"]'));
    if (!radios.length) return;

    const initVal = input ? input.value : '';
    const enabled = () => radios.filter((el) => !el.disabled);

    const select = (target, focus, emit) => {
      for (const el of radios) {
        const active = el === target;
        el.setAttribute('aria-checked', active ? 'true' : 'false');
        el.dataset.state = active ? 'checked' : 'unchecked';
        el.tabIndex = active ? 0 : -1;
      }
      if (input) {
        input.value = target.dataset.value || '';
        if (emit) input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (focus) target.focus();
    };

    for (const radio of radios) {
      radio.addEventListener('click', () => { if (!radio.disabled) select(radio, false, true); }, { signal: ac.signal });
      radio.addEventListener('keydown', (e) => {
        const list = enabled();
        const i = list.indexOf(radio);
        if (i < 0) return;
        if (e.key === ' ') { e.preventDefault(); select(radio, false, true); return; }
        const next = e.key === 'ArrowDown' || e.key === 'ArrowRight' ? list[(i + 1) % list.length]
          : e.key === 'ArrowUp' || e.key === 'ArrowLeft' ? list[(i - 1 + list.length) % list.length]
          : e.key === 'Home' ? list[0]
          : e.key === 'End' ? list[list.length - 1] : null;
        if (next) { e.preventDefault(); select(next, true, true); }
      }, { signal: ac.signal });
    }

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => {
          const orig = radios.find((el) => (el.dataset.value || '') === initVal);
          if (orig) select(orig, false, false);
        }, 0);
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-radio-group')) customElements.define('ch-radio-group', ChRadioGroup);
