class ChDataTable extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    this._lastIndex = -1;
    const body = this.querySelector('[data-table-body]');
    const getMaster = () => this.querySelector('[data-table-select-all]');
    const getRows = () => Array.from(this.querySelectorAll('[data-table-row-select]'));
    const getBar = () => this.querySelector('[data-bulk-bar]');
    const getCount = () => this.querySelector('[data-selected-count]');

    const sync = (emit = false) => {
      const rows = getRows();
      const checked = rows.filter((cb) => cb.checked);
      const count = checked.length;
      const total = rows.length;

      for (const cb of rows) {
        const tr = cb.closest('tr');
        if (tr) {
          tr.setAttribute('aria-selected', cb.checked ? 'true' : 'false');
          if (cb.checked) tr.setAttribute('data-selected', '');
          else tr.removeAttribute('data-selected');
        }
      }

      const master = getMaster();
      if (master) {
        master.checked = total > 0 && count === total;
        master.indeterminate = count > 0 && count < total;
      }

      const bar = getBar();
      if (bar) bar.hidden = count === 0;

      const label = getCount();
      if (label) label.textContent = `${count} selected`;

      if (emit) {
        this.dispatchEvent(
          new CustomEvent('ch-selection-change', {
            bubbles: true,
            detail: {
              count,
              values: checked.map((cb) => cb.value),
            },
          })
        );
      }
    };

    this.addEventListener(
      'click',
      (e) => {
        const target = e.target;
        if (!(target instanceof Element)) return;

        const clearBtn = target.closest('[data-table-clear-selection]');
        if (clearBtn) {
          for (const cb of getRows()) cb.checked = false;
          this._lastIndex = -1;
          sync(true);
          return;
        }

        const cb = target.closest('[data-table-row-select]');
        if (cb instanceof HTMLInputElement) {
          const rows = getRows();
          const idx = rows.indexOf(cb);
          if (e.shiftKey && this._lastIndex !== -1 && idx !== -1) {
            const lo = Math.min(this._lastIndex, idx);
            const hi = Math.max(this._lastIndex, idx);
            for (let i = lo; i <= hi; i++) rows[i].checked = cb.checked;
          }
          if (idx !== -1) this._lastIndex = idx;
          sync(true);
        }
      },
      { signal: ac.signal }
    );

    this.addEventListener(
      'change',
      (e) => {
        const target = e.target;
        if (!(target instanceof HTMLInputElement)) return;
        if (target.hasAttribute('data-table-select-all')) {
          const on = target.checked;
          for (const cb of getRows()) cb.checked = on;
          this._lastIndex = -1;
          sync(true);
        } else if (target.hasAttribute('data-table-row-select')) {
          sync(true);
        }
      },
      { signal: ac.signal }
    );

    if (body && 'MutationObserver' in window) {
      this._mo = new MutationObserver(() => sync(false));
      this._mo.observe(body, { childList: true, subtree: true });
      ac.signal.addEventListener('abort', () => this._mo?.disconnect());
    }

    sync(false);
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-data-table')) customElements.define('ch-data-table', ChDataTable);
