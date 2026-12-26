class ChFileDropzone extends HTMLElement {
  connectedCallback() {
    this._ac?.abort();
    const ac = new AbortController();
    this._ac = ac;

    const area = this.querySelector('[data-dropzone-area]');
    const input = this.querySelector('[data-dropzone-input]');
    const list = this.querySelector('[data-dropzone-list]');
    const err = this.querySelector('[data-dropzone-error]');
    const clearBtn = this.querySelector('[data-dropzone-clear]');
    if (!area || !input) return;

    const maxBytes = Number(this.dataset.maxBytes || 0);
    const fmt = (b) => {
      if (b < 1024) return `${b} B`;
      if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
      return `${(b / (1024 * 1024)).toFixed(1)} MB`;
    };

    const renderFiles = (files) => {
      const arr = Array.from(files || []);
      let tooBig = null;
      if (maxBytes > 0) {
        tooBig = arr.find((f) => f.size > maxBytes) || null;
      }
      if (err) {
        if (tooBig) {
          err.textContent = `${tooBig.name} exceeds ${fmt(maxBytes)} limit.`;
          err.hidden = false;
        } else {
          err.textContent = '';
          err.hidden = true;
        }
      }
      if (list) {
        const items = arr.map((f) => {
          const li = document.createElement('li');
          li.textContent = `${f.name} (${fmt(f.size)})`;
          return li;
        });
        list.replaceChildren(...items);
        list.hidden = items.length === 0;
      }
      if (clearBtn) clearBtn.hidden = arr.length === 0;
    };

    const stop = (e) => {
      e.preventDefault();
      e.stopPropagation();
    };

    area.addEventListener('dragenter', (e) => {
      stop(e);
      area.setAttribute('data-drag-over', '');
    }, { signal: ac.signal });

    area.addEventListener('dragover', (e) => {
      stop(e);
      area.setAttribute('data-drag-over', '');
    }, { signal: ac.signal });

    area.addEventListener('dragleave', (e) => {
      stop(e);
      if (e.target === area) area.removeAttribute('data-drag-over');
    }, { signal: ac.signal });

    area.addEventListener('drop', (e) => {
      stop(e);
      area.removeAttribute('data-drag-over');
      const dt = e.dataTransfer;
      if (!dt || !dt.files || dt.files.length === 0) return;
      if (typeof DataTransfer !== 'undefined') {
        const next = new DataTransfer();
        const incoming = input.multiple ? Array.from(dt.files) : [dt.files[0]];
        for (const f of incoming) next.items.add(f);
        input.files = next.files;
      }
      input.dispatchEvent(new Event('change', { bubbles: true }));
    }, { signal: ac.signal });

    input.addEventListener('change', () => renderFiles(input.files), { signal: ac.signal });

    if (clearBtn) {
      clearBtn.addEventListener('click', () => {
        input.value = '';
        renderFiles([]);
      }, { signal: ac.signal });
    }

    const form = this.closest('form');
    if (form) {
      form.addEventListener('reset', () => {
        setTimeout(() => renderFiles([]), 0);
      }, { signal: ac.signal });
    }
  }

  disconnectedCallback() {
    this._ac?.abort();
  }
}

if (!customElements.get('ch-file-dropzone')) {
  customElements.define('ch-file-dropzone', ChFileDropzone);
}
