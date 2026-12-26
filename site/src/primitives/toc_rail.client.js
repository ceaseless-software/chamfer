class ChTocRail extends HTMLElement {
  connectedCallback() {
    this._ac = new AbortController();
    const { signal } = this._ac;
    this._links = Array.from(this.querySelectorAll('a[data-toc-id]'));
    if (this._links.length === 0) return;

    this._ids = this._links.map((a) => a.getAttribute('data-toc-id'));
    this._sections = this._ids
      .map((id) => document.getElementById(id))
      .filter((el) => Boolean(el));
    if (this._sections.length === 0) return;

    this._visible = new Set();

    for (const link of this._links) {
      link.addEventListener(
        'click',
        () => {
          const id = link.getAttribute('data-toc-id');
          if (id) this._setActive(id);
        },
        { signal }
      );
    }

    if ('IntersectionObserver' in window) {
      this._io = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            if (entry.isIntersecting) {
              this._visible.add(entry.target.id);
            } else {
              this._visible.delete(entry.target.id);
            }
          }
          if (window.scrollY < 160) {
            this._setActive(this._ids[0]);
            return;
          }
          const atBottom =
            window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 48;
          if (atBottom) {
            this._setActive(this._ids[this._ids.length - 1]);
            return;
          }
          for (const id of this._ids) {
            if (this._visible.has(id)) {
              this._setActive(id);
              return;
            }
          }
        },
        { rootMargin: '-16% 0px -68% 0px', threshold: 0 }
      );
      for (const sec of this._sections) {
        this._io.observe(sec);
      }
    }

    window.addEventListener(
      'scroll',
      () => {
        if (window.scrollY < 160) {
          this._setActive(this._ids[0]);
        } else if (
          window.innerHeight + window.scrollY >= document.documentElement.scrollHeight - 48
        ) {
          this._setActive(this._ids[this._ids.length - 1]);
        }
      },
      { passive: true, signal }
    );
  }

  disconnectedCallback() {
    if (this._io) {
      this._io.disconnect();
      this._io = null;
    }
    if (this._ac) {
      this._ac.abort();
      this._ac = null;
    }
  }

  _setActive(activeId) {
    for (const link of this._links) {
      if (link.getAttribute('data-toc-id') === activeId) {
        link.setAttribute('aria-current', 'true');
      } else {
        link.removeAttribute('aria-current');
      }
    }
  }
}

if (!customElements.get('ch-toc-rail')) {
  customElements.define('ch-toc-rail', ChTocRail);
}
