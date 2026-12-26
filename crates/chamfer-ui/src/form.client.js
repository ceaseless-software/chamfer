class ChForm extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const form = this.querySelector('form');
    if (!form) return;

    const clearControl = (el) => {
      if (!(el instanceof HTMLElement)) return;
      if (typeof el.setCustomValidity === 'function') {
        el.setCustomValidity('');
      }
      el.removeAttribute('aria-invalid');
      const field = el.closest('[data-field]');
      if (field) {
        field.removeAttribute('data-invalid');
        const err = field.querySelector('[data-field-error]');
        if (err) {
          err.textContent = '';
          err.hidden = true;
          err.removeAttribute('role');
        }
      }
    };

    const markInvalid = (el, message) => {
      el.setAttribute('aria-invalid', 'true');
      const field = el.closest('[data-field]');
      if (field) {
        field.setAttribute('data-invalid', '');
        const err = field.querySelector('[data-field-error]');
        if (err) {
          err.textContent = message;
          err.hidden = false;
          err.setAttribute('role', 'alert');
        }
      }
    };

    if (this.hasAttribute('data-focus-first-error')) {
      const first = form.querySelector('[aria-invalid="true"]');
      if (first instanceof HTMLElement && first.offsetParent !== null) {
        first.focus();
      }
    }

    form.addEventListener(
      'input',
      (e) => {
        if (e.target instanceof Element) clearControl(e.target);
      },
      { signal: ac.signal }
    );

    form.addEventListener(
      'change',
      (e) => {
        if (e.target instanceof Element) clearControl(e.target);
      },
      { signal: ac.signal }
    );

    if (this.hasAttribute('data-client-validate')) {
      form.addEventListener(
        'submit',
        (e) => {
          if (form.checkValidity()) return;
          e.preventDefault();
          let first = null;
          for (const el of Array.from(form.elements)) {
            if (!('validity' in el) || el.willValidate === false) continue;
            if (!el.validity.valid) {
              markInvalid(el, el.validationMessage || 'Please check this field.');
              if (!first) first = el;
            } else {
              clearControl(el);
            }
          }
          if (first instanceof HTMLElement) first.focus();
        },
        { signal: ac.signal }
      );
    }
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-form')) customElements.define('ch-form', ChForm);
