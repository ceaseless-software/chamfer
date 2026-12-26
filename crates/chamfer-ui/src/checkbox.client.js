class ChCheckbox extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const input = this.querySelector('input[type="checkbox"]');
    const ind = this.querySelector('[data-checkbox-indicator]');
    if (!input) return;

    const initChecked = input.checked;
    const initInd = this.hasAttribute('data-indeterminate');

    const sync = (isInd) => {
      input.indeterminate = isInd;
      const s = isInd ? 'indeterminate' : input.checked ? 'checked' : 'unchecked';
      this.dataset.state = s;
      if (ind) ind.dataset.state = s;
      if (isInd) this.setAttribute('data-indeterminate', '');
      else this.removeAttribute('data-indeterminate');
    };

    sync(initInd);
    input.addEventListener('change', () => sync(false), { signal: ac.signal });

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => { input.checked = initChecked; sync(initInd); }, 0);
      }, { signal: ac.signal });
    }
  }
  disconnectedCallback() { this._ac?.abort(); }
}

if (!customElements.get('ch-checkbox')) customElements.define('ch-checkbox', ChCheckbox);
