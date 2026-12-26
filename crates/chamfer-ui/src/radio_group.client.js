class ChRadioGroup extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const input = this.querySelector('[data-radio-input]');
    const radios = Array.from(this.querySelectorAll('[role="radio"]'));
    if (radios.length === 0) return;

    const enabledRadios = () => radios.filter((el) => !el.disabled);

    const select = (target, focus) => {
      for (const el of radios) {
        const active = el === target;
        el.setAttribute('aria-checked', active ? 'true' : 'false');
        el.dataset.state = active ? 'checked' : 'unchecked';
        el.tabIndex = active ? 0 : -1;
      }
      if (input) {
        input.value = target.dataset.value || '';
        input.dispatchEvent(new Event('change', { bubbles: true }));
      }
      if (focus) target.focus();
    };

    for (const radio of radios) {
      radio.addEventListener(
        'click',
        () => {
          if (!radio.disabled) select(radio, false);
        },
        { signal: ac.signal }
      );
      radio.addEventListener(
        'keydown',
        (event) => {
          const enabled = enabledRadios();
          const idx = enabled.indexOf(radio);
          if (idx === -1) return;
          let target = null;
          if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
            target = enabled[(idx + 1) % enabled.length];
          } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
            target = enabled[(idx - 1 + enabled.length) % enabled.length];
          } else if (event.key === 'Home') {
            target = enabled[0];
          } else if (event.key === 'End') {
            target = enabled[enabled.length - 1];
          }
          if (target) {
            event.preventDefault();
            select(target, true);
          }
        },
        { signal: ac.signal }
      );
    }
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-radio-group')) {
  customElements.define('ch-radio-group', ChRadioGroup);
}
