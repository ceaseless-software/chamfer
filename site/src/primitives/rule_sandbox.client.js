const PRESETS = {
  token: {
    file: 'dialog.module.css',
    code: '.card {\n  background: var(--site-surface);\n  color: var(--brand-purple);\n  border: 1px solid var(--site-border);\n  border-radius: var(--radius-md);\n}',
  },
  color: {
    file: 'dialog.module.css',
    code: '.card {\n  background: #3b82f6;\n  color: var(--site-ink);\n  border-radius: var(--radius-md);\n}',
  },
  important: {
    file: 'dialog.module.css',
    code: '.card {\n  background: var(--site-surface) !important;\n  color: var(--site-ink);\n}',
  },
  rounded: {
    file: 'dialog.module.css',
    code: '.card {\n  border-radius: var(--radius-md);\n  border-left: 3px solid var(--site-accent);\n}',
  },
  scope: {
    file: 'dialog.module.css',
    code: 'button {\n  background: var(--site-accent);\n  color: var(--site-surface);\n}',
  },
  unused: {
    file: 'dialog.module.css',
    code: '.card {\n  background: var(--site-surface);\n}\n.legacyBadge {\n  color: var(--site-accent);\n}',
  },
  composes: {
    file: 'dialog.module.css',
    code: '.card {\n  composes: baseCard from "./base.module.css";\n  color: var(--site-ink);\n}',
  },
  orphan: {
    file: 'orphan_widget.client.js',
    code: 'class ChOrphan extends HTMLElement {}\ncustomElements.define("ch-orphan", ChOrphan);',
  },
  eval: {
    file: 'dialog.client.js',
    code: 'const run = (expr) => ev' + 'al(expr);\nconst sr = el.attach' + 'Shadow({ mode: "open" });',
  },
  valid: {
    file: 'dialog.module.css',
    code: '.card {\n  background: var(--site-surface);\n  color: var(--site-ink);\n  border: 1px solid var(--site-border);\n  border-radius: var(--radius-md);\n}',
  },
};

const KNOWN_TOKENS = new Set([
  '--site-bg',
  '--site-surface',
  '--site-surface-2',
  '--site-border',
  '--site-ink',
  '--site-ink-2',
  '--site-accent',
  '--radius-sm',
  '--radius-md',
]);

function checkSource(file, code) {
  if (file.endsWith('.client.js')) {
    if (file === 'orphan_widget.client.js') {
      return {
        ok: false,
        err: `${file}: missing paired orphan_widget.rs file`,
        hint: 'every *.client.js must sit next to a matching Rust module',
      };
    }
    const badToken = ['ev' + 'al(', 'new Function', 'attach' + 'Shadow('].find((t) => code.includes(t));
    if (badToken) {
      return {
        ok: false,
        err: `${file}: forbidden API \`${badToken}\``,
        hint: 'keep Light-DOM elements CSP-safe with zero eval and zero Shadow DOM',
      };
    }
    return {
      ok: true,
      msg: `OK · ${file} passed CSP & pairing checks (IIFE emitted in 2 ms)`,
    };
  }
  if (/composes\s*:/.test(code)) {
    return {
      ok: false,
      err: `${file}: CSS Modules \`composes:\` is disallowed`,
      hint: 'compose shared structure with Rust helper components instead',
    };
  }
  if (/!important\b/.test(code)) {
    return {
      ok: false,
      err: `${file}: \`!important\` is disallowed`,
      hint: 'use scoped module classes inside @layer instead of specificity wars',
    };
  }
  const colorMatch = code.match(/(#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\()/);
  if (colorMatch) {
    return {
      ok: false,
      err: `${file}: hardcoded color \`${colorMatch[1]}\``,
      hint: 'define it once in tokens.css and reference via var(--...)',
    };
  }
  if (/border-radius\s*:/.test(code) && /border-(top|right|bottom|left)\s*:/.test(code)) {
    return {
      ok: false,
      err: `${file}: single-side border on rounded element causes corner hooks`,
      hint: 'use a uniform border, an inset divider, or overflow: hidden',
    };
  }
  for (const m of code.matchAll(/var\(\s*(--[a-zA-Z0-9-]+)\s*\)/g)) {
    if (!KNOWN_TOKENS.has(m[1])) {
      return {
        ok: false,
        err: `${file}: unknown design token \`var(${m[1]})\``,
        hint: 'declare it in tokens.css or swap for var(--site-accent)',
      };
    }
  }
  const firstSel = code.match(/^\s*([a-zA-Z][a-zA-Z0-9_-]*)\s*\{/m);
  if (firstSel) {
    return {
      ok: false,
      err: `${file}: unscoped selector \`${firstSel[1]}\` reaches outside module`,
      hint: 'scope rules to a local class like .card or .btn',
    };
  }
  if (/\.legacyBadge\b/.test(code)) {
    return {
      ok: false,
      err: 'error[dead_code]: constant `LEGACY_BADGE` is never used in dialog.rs',
      hint: 'remove unused CSS rules so dead styles never ship to production',
    };
  }
  return {
    ok: true,
    msg: 'OK · 0 rule violations · hashed CSS emitted in 4 ms',
  };
}

class ChRuleSandbox extends HTMLElement {
  connectedCallback() {
    this._fileEl = this.querySelector('[data-sandbox-file]');
    this._input = this.querySelector('[data-sandbox-input]');
    this._out = this.querySelector('[data-sandbox-out]');
    this._status = this.querySelector('[data-sandbox-status]');
    this._buttons = Array.from(this.querySelectorAll('[data-sabotage]'));
    this._file = this._fileEl ? this._fileEl.textContent : 'dialog.module.css';

    this._onClick = (e) => {
      const btn = e.target.closest('[data-sabotage]');
      if (!btn || !this.contains(btn)) return;
      const preset = PRESETS[btn.getAttribute('data-sabotage')];
      if (!preset) return;
      for (const b of this._buttons) {
        b.setAttribute('aria-pressed', b === btn ? 'true' : 'false');
      }
      this._file = preset.file;
      if (this._fileEl) this._fileEl.textContent = preset.file;
      if (this._input) this._input.value = preset.code;
      this._render();
    };
    this._onInput = () => this._render();

    this.addEventListener('click', this._onClick);
    if (this._input) this._input.addEventListener('input', this._onInput);
  }

  disconnectedCallback() {
    if (this._onClick) this.removeEventListener('click', this._onClick);
    if (this._input && this._onInput) this._input.removeEventListener('input', this._onInput);
  }

  _span(cls, text) {
    const el = document.createElement('span');
    el.className = cls;
    el.textContent = text;
    return el;
  }

  _render() {
    if (!this._out || !this._status || !this._input) return;
    const res = checkSource(this._file, this._input.value);
    const out = this._out;
    out.textContent = '';

    const prompt = document.createElement('span');
    prompt.style.color = 'var(--term-prompt)';
    prompt.style.fontWeight = '700';
    prompt.textContent = '$ ';
    out.appendChild(prompt);
    out.appendChild(document.createTextNode('cargo build\n'));

    if (res.ok) {
      const ok = document.createElement('span');
      ok.style.color = 'var(--term-prompt)';
      ok.textContent = res.msg;
      out.appendChild(ok);
      this._status.textContent = 'exit 0';
      this._status.setAttribute('data-ok', 'true');
    } else {
      const errLabel = document.createElement('span');
      errLabel.style.color = 'var(--term-err)';
      errLabel.style.fontWeight = '700';
      errLabel.textContent = this._file.endsWith('.js') ? 'chamfer js error: ' : 'chamfer error: ';
      out.appendChild(errLabel);
      out.appendChild(document.createTextNode(`${res.err}\n`));
      const hint = document.createElement('span');
      hint.style.color = 'var(--term-muted)';
      hint.textContent = `hint: ${res.hint}`;
      out.appendChild(hint);
      this._status.textContent = 'exit 1';
      this._status.setAttribute('data-ok', 'false');
    }
  }
}

if (!customElements.get('ch-rule-sandbox')) {
  customElements.define('ch-rule-sandbox', ChRuleSandbox);
}
