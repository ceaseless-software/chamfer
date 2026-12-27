mod selectors;

pub use lightningcss::targets::{Browsers, Targets};
use lightningcss::{
    css_modules::{Config as CssModulesConfig, Pattern},
    declaration::DeclarationBlock,
    properties::{
        custom::{CustomPropertyName, Function, Token, TokenOrValue, UnresolvedColor, Variable},
        Property, PropertyId,
    },
    stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet},
    traits::Parse,
    values::color::CssColor,
    visit_types,
    visitor::{Visit, VisitTypes, Visitor},
};
use std::{
    collections::{BTreeMap, HashSet},
    convert::Infallible,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

pub fn modern_targets() -> Targets {
    Targets::from(Browsers {
        chrome: Some(111 << 16),
        firefox: Some(113 << 16),
        safari: Some((16 << 16) | (4 << 8)),
        ..Default::default()
    })
}

#[derive(Debug, Clone)]
pub struct CompileConfig {
    pub src_dir: PathBuf,
    pub token_css_files: Vec<PathBuf>,
    pub out_css_path: PathBuf,
    pub out_hash_path: PathBuf,
    pub out_rs_path: PathBuf,
    pub out_tokens_rs_path: Option<PathBuf>,
    pub layer_name: Option<String>,
    pub targets: Targets,
    pub max_css_bytes: Option<usize>,
    pub exclude_dirs: Vec<String>,
    pub require_paired_rs: bool,
    pub emit_cargo_directives: bool,
}

impl Default for CompileConfig {
    fn default() -> Self {
        Self {
            src_dir: PathBuf::new(),
            token_css_files: Vec::new(),
            out_css_path: PathBuf::new(),
            out_hash_path: PathBuf::new(),
            out_rs_path: PathBuf::new(),
            out_tokens_rs_path: None,
            layer_name: None,
            targets: Targets::default(),
            max_css_bytes: None,
            exclude_dirs: Vec::new(),
            require_paired_rs: true,
            emit_cargo_directives: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompileOutput {
    pub css: String,
    pub css_hash: String,
    pub styles_rs: String,
    pub tokens_rs: Option<String>,
    pub module_count: usize,
    pub class_count: usize,
    pub token_count: usize,
    pub styles_rs_changed: bool,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone)]
pub struct ClientJsConfig {
    pub src_dir: PathBuf,
    pub out_js_path: PathBuf,
    pub out_hash_path: PathBuf,
    pub max_js_bytes: Option<usize>,
    pub include_stems: Option<Vec<String>>,
    pub exclude_dirs: Vec<String>,
    pub require_paired_rs: bool,
    pub emit_cargo_directives: bool,
}

impl Default for ClientJsConfig {
    fn default() -> Self {
        Self {
            src_dir: PathBuf::new(),
            out_js_path: PathBuf::new(),
            out_hash_path: PathBuf::new(),
            max_js_bytes: None,
            include_stems: None,
            exclude_dirs: Vec::new(),
            require_paired_rs: true,
            emit_cargo_directives: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClientJsOutput {
    pub js: String,
    pub js_hash: String,
    pub script_count: usize,
    pub elapsed_ms: u128,
}

struct TokenCollector {
    defined: HashSet<String>,
}

impl<'i> Visitor<'i> for TokenCollector {
    type Error = Infallible;

    fn visit_types(&self) -> VisitTypes {
        visit_types!(PROPERTIES)
    }

    fn visit_declaration_block(
        &mut self,
        decls: &mut DeclarationBlock<'i>,
    ) -> Result<(), Self::Error> {
        for prop in decls
            .declarations
            .iter()
            .chain(decls.important_declarations.iter())
        {
            if let Property::Custom(custom) = prop {
                if let CustomPropertyName::Custom(name) = &custom.name {
                    self.defined.insert(name.0.to_string());
                }
            }
        }
        decls.visit_children(self)
    }
}

struct GovernanceVisitor<'a> {
    rel_path: String,
    global_tokens: &'a HashSet<String>,
    local_tokens: &'a HashSet<String>,
    errors: &'a mut Vec<String>,
    idents_may_be_colors: bool,
}

fn is_single_side_border(prop: &Property<'_>) -> Option<&'static str> {
    match prop.property_id() {
        PropertyId::BorderTop => Some("border-top"),
        PropertyId::BorderRight => Some("border-right"),
        PropertyId::BorderBottom => Some("border-bottom"),
        PropertyId::BorderLeft => Some("border-left"),
        PropertyId::BorderBlockStart => Some("border-block-start"),
        PropertyId::BorderBlockEnd => Some("border-block-end"),
        PropertyId::BorderInlineStart => Some("border-inline-start"),
        PropertyId::BorderInlineEnd => Some("border-inline-end"),
        PropertyId::BorderTopWidth => Some("border-top-width"),
        PropertyId::BorderRightWidth => Some("border-right-width"),
        PropertyId::BorderBottomWidth => Some("border-bottom-width"),
        PropertyId::BorderLeftWidth => Some("border-left-width"),
        PropertyId::BorderBlockStartWidth => Some("border-block-start-width"),
        PropertyId::BorderBlockEndWidth => Some("border-block-end-width"),
        PropertyId::BorderInlineStartWidth => Some("border-inline-start-width"),
        PropertyId::BorderInlineEndWidth => Some("border-inline-end-width"),
        PropertyId::BorderTopColor => Some("border-top-color"),
        PropertyId::BorderRightColor => Some("border-right-color"),
        PropertyId::BorderBottomColor => Some("border-bottom-color"),
        PropertyId::BorderLeftColor => Some("border-left-color"),
        _ => None,
    }
}

const COLOR_FUNCTIONS: &[&str] = &[
    "rgb", "rgba", "hsl", "hsla", "hwb", "lab", "lch", "oklab", "oklch", "color",
];

fn is_color_function(name: &str) -> bool {
    ["color-mix", "light-dark"]
        .iter()
        .chain(COLOR_FUNCTIONS)
        .any(|function| name.eq_ignore_ascii_case(function))
}

/// True for `oklch(0.7 0.1 20 / var(--a))`, false when every channel comes from a token,
/// as in `rgb(from var(--text) r g b / 50%)`.
fn has_literal_channels(function: &Function<'_>) -> bool {
    if !COLOR_FUNCTIONS
        .iter()
        .any(|name| function.name.0.eq_ignore_ascii_case(name))
    {
        return false;
    }
    let mut channels = function
        .arguments
        .0
        .iter()
        .filter(|arg| !arg.is_whitespace())
        .take_while(|arg| !matches!(arg, TokenOrValue::Token(Token::Delim('/'))))
        .peekable();
    if let Some(TokenOrValue::Token(Token::Ident(first))) = channels.peek() {
        if first.eq_ignore_ascii_case("from") {
            return false;
        }
    }
    channels.any(|arg| {
        matches!(
            arg,
            TokenOrValue::Token(Token::Number { .. } | Token::Percentage { .. })
                | TokenOrValue::Angle(_)
        )
    })
}

fn is_named_color(ident: &str) -> bool {
    matches!(CssColor::parse_string(ident), Ok(CssColor::RGBA(rgba)) if rgba.alpha != 0)
}

/// Properties whose values can hold author-chosen names, which may happen to match a color name.
fn takes_free_form_idents(property: &str) -> bool {
    [
        "animation",
        "transition",
        "grid",
        "font",
        "counter",
        "container",
        "view-transition",
        "will-change",
        "list-style",
        "content",
        "quotes",
    ]
    .iter()
    .any(|prefix| property.starts_with(prefix))
}

impl GovernanceVisitor<'_> {
    fn reject_color(&mut self, color: &str) {
        self.errors.push(format!(
            "{}: hardcoded color literal `{color}` is disallowed in component CSS (use a `var(--*)` token from tokens.css)",
            self.rel_path
        ));
    }
}

fn is_border_radius(prop: &Property<'_>) -> bool {
    matches!(
        prop.property_id(),
        PropertyId::BorderRadius(_)
            | PropertyId::BorderTopLeftRadius(_)
            | PropertyId::BorderTopRightRadius(_)
            | PropertyId::BorderBottomRightRadius(_)
            | PropertyId::BorderBottomLeftRadius(_)
            | PropertyId::BorderStartStartRadius
            | PropertyId::BorderStartEndRadius
            | PropertyId::BorderEndStartRadius
            | PropertyId::BorderEndEndRadius
    )
}

impl<'i, 'a> Visitor<'i> for GovernanceVisitor<'a> {
    type Error = Infallible;

    fn visit_types(&self) -> VisitTypes {
        visit_types!(RULES | PROPERTIES | TOKENS | COLORS | VARIABLES)
    }

    fn visit_declaration_block(
        &mut self,
        decls: &mut DeclarationBlock<'i>,
    ) -> Result<(), Self::Error> {
        if !decls.important_declarations.is_empty() {
            for prop in &decls.important_declarations {
                self.errors.push(format!(
                    "{}: `!important` is disallowed on `{:?}`",
                    self.rel_path,
                    prop.property_id()
                ));
            }
        }

        decls.visit_children(self)
    }

    fn visit_variable(&mut self, var: &mut Variable<'i>) -> Result<(), Self::Error> {
        let name = var.name.ident.0.as_ref();
        if !self.global_tokens.contains(name) && !self.local_tokens.contains(name) {
            self.errors.push(format!(
                "{}: unknown design token `var({name})` (not defined in token CSS or this module)",
                self.rel_path
            ));
        }
        var.visit_children(self)
    }

    fn visit_property(&mut self, property: &mut Property<'i>) -> Result<(), Self::Error> {
        if matches!(property, Property::Composes(_)) {
            self.errors.push(format!(
                "{}: `composes:` is disallowed (compose classes in Rust with `cx()` instead)",
                self.rel_path
            ));
        }
        let id = property.property_id();
        let outer = std::mem::replace(
            &mut self.idents_may_be_colors,
            !takes_free_form_idents(id.name()),
        );
        property.visit_children(self)?;
        self.idents_may_be_colors = outer;
        Ok(())
    }

    fn visit_token(&mut self, token: &mut TokenOrValue<'i>) -> Result<(), Self::Error> {
        match token {
            TokenOrValue::UnresolvedColor(
                UnresolvedColor::RGB { .. } | UnresolvedColor::HSL { .. },
            ) => self.reject_color("rgb()/hsl() with literal channels"),
            TokenOrValue::Function(function) if has_literal_channels(function) => {
                self.reject_color(&format!("{}()", function.name.0))
            }
            TokenOrValue::Function(function) if is_color_function(&function.name.0) => {
                let outer = std::mem::replace(&mut self.idents_may_be_colors, true);
                token.visit_children(self)?;
                self.idents_may_be_colors = outer;
                return Ok(());
            }
            TokenOrValue::Token(Token::Ident(ident))
                if self.idents_may_be_colors && is_named_color(ident) =>
            {
                let ident = ident.to_string();
                self.reject_color(&ident);
            }
            _ => {}
        }
        token.visit_children(self)
    }

    fn visit_color(&mut self, color: &mut CssColor) -> Result<(), Self::Error> {
        let allowed = match color {
            CssColor::CurrentColor | CssColor::System(_) => true,
            CssColor::RGBA(rgba) => rgba.alpha == 0,
            _ => false,
        };
        if !allowed {
            self.reject_color(&format!("{color:?}"));
        }
        color.visit_children(self)
    }
}

fn is_excluded_dir(root: &Path, dir: &Path, exclude_dirs: &[String]) -> bool {
    if exclude_dirs.is_empty() {
        return false;
    }
    let Ok(rel) = dir.strip_prefix(root) else {
        return false;
    };
    let rel = rel.to_string_lossy().replace('\\', "/");
    let rel = rel.trim_matches('/');
    if rel.is_empty() {
        return false;
    }
    exclude_dirs.iter().any(|entry| {
        let trimmed = entry.replace('\\', "/");
        let trimmed = trimmed.trim_matches('/');
        !trimmed.is_empty() && (rel == trimmed || rel.starts_with(&format!("{trimmed}/")))
    })
}

fn collect_module_css_files(
    root: &Path,
    dir: &Path,
    exclude_dirs: &[String],
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if !dir.exists() || is_excluded_dir(root, dir, exclude_dirs) {
        return Ok(());
    }
    let entries = fs::read_dir(dir)
        .map_err(|err| format!("failed to read directory {}: {err}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("failed to read dir entry: {err}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_module_css_files(root, &path, exclude_dirs, out)?;
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".module.css"))
        {
            out.push(path);
        }
    }
    Ok(())
}

fn to_screaming_snake(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    let mut prev_lower_or_digit = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && prev_lower_or_digit {
                out.push('_');
            }
            out.push(ch.to_ascii_uppercase());
            prev_lower_or_digit = ch.is_ascii_lowercase() || ch.is_ascii_digit();
        } else {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            prev_lower_or_digit = false;
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        out.insert_str(0, "C_");
    }
    out
}

fn to_module_ident(stem: &str) -> String {
    let mut out = String::with_capacity(stem.len());
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push('_');
        }
    }
    if out.is_empty() || out.as_bytes()[0].is_ascii_digit() {
        out.insert_str(0, "m_");
    }
    out
}

fn strip_css_comments(css: &str) -> String {
    let bytes = css.as_bytes();
    let mut out = String::with_capacity(css.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn lint_module_syntax(rel_path: &str, raw_css: &str, errors: &mut Vec<String>) {
    let clean = strip_css_comments(raw_css);

    let mut search = clean.as_str();
    while let Some(pos) = search.find(":global(") {
        let rest = &search[pos + ":global(".len()..];
        let trimmed = rest.trim_start();
        let allowed = trimmed.starts_with("[data-theme") || trimmed.starts_with(":root");
        if !allowed {
            let preview: String = trimmed.chars().take(28).collect();
            errors.push(format!(
                "{rel_path}: disallowed `:global({preview}...)` — only `[data-theme...]` or `:root` allowed"
            ));
        }
        search = rest;
    }

    if clean.contains(":global {") || clean.contains(":global{") {
        errors.push(format!(
            "{rel_path}: bare `:global {{ ... }}` blocks are disallowed"
        ));
    }
}

fn fnv1a_12(data: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")[..12].to_string()
}

pub fn extract_defined_tokens(
    token_files: &[PathBuf],
    emit_cargo_directives: bool,
) -> Result<HashSet<String>, Vec<String>> {
    let mut errors = Vec::new();
    let mut collector = TokenCollector {
        defined: HashSet::new(),
    };
    for path in token_files {
        if emit_cargo_directives {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                errors.push(format!(
                    "failed to read token CSS {}: {err}",
                    path.display()
                ));
                continue;
            }
        };
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("tokens.css")
            .to_string();
        match StyleSheet::parse(
            &raw,
            ParserOptions {
                filename,
                ..Default::default()
            },
        ) {
            Ok(mut sheet) => {
                let _ = sheet.visit(&mut collector);
            }
            Err(err) => errors.push(format!(
                "failed to parse token CSS {}: {err}",
                path.display()
            )),
        };
    }
    if errors.is_empty() {
        Ok(collector.defined)
    } else {
        Err(errors)
    }
}

pub fn compile_styles(cfg: &CompileConfig) -> Result<CompileOutput, Vec<String>> {
    let start = Instant::now();
    let mut errors = Vec::new();

    let global_tokens =
        match extract_defined_tokens(&cfg.token_css_files, cfg.emit_cargo_directives) {
            Ok(tokens) => tokens,
            Err(errs) => {
                errors.extend(errs);
                HashSet::new()
            }
        };

    // Watching the directory is what makes Cargo notice newly added modules.
    if cfg.emit_cargo_directives {
        println!("cargo:rerun-if-changed={}", cfg.src_dir.display());
    }

    let mut module_files = Vec::new();
    if let Err(err) = collect_module_css_files(
        &cfg.src_dir,
        &cfg.src_dir,
        &cfg.exclude_dirs,
        &mut module_files,
    ) {
        errors.push(err);
    }
    module_files.sort();

    let mut modules: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut module_origins: BTreeMap<String, String> = BTreeMap::new();
    let mut inner_css = String::with_capacity(65_536);
    let mut class_count = 0usize;

    for path in &module_files {
        if cfg.emit_cargo_directives {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        let rel = path
            .strip_prefix(&cfg.src_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.module.css");
        let stem = file_name.strip_suffix(".module.css").unwrap_or(file_name);

        if cfg.require_paired_rs {
            let sibling_rs = path.with_file_name(format!("{stem}.rs"));
            if !sibling_rs.exists() {
                errors.push(format!(
                    "{rel}: orphan CSS module (expected paired component file {})",
                    sibling_rs.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
        }

        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                errors.push(format!("{rel}: failed to read file: {err}"));
                continue;
            }
        };

        lint_module_syntax(&rel, &raw, &mut errors);

        // Strip `.module` from filename passed to lightningcss so generated classes
        // read cleanly (`thread_row_<hash>_row` instead of `thread_row-module_<hash>_row`).
        let clean_filename = rel.replace(".module.css", ".css");
        let pattern = Pattern::parse("[name]_[hash]_[local]").expect("valid CSS module pattern");
        let css_modules_cfg = CssModulesConfig {
            pattern,
            dashed_idents: false,
            ..Default::default()
        };

        let mut sheet = match StyleSheet::parse(
            &raw,
            ParserOptions {
                filename: clean_filename,
                css_modules: Some(css_modules_cfg),
                ..Default::default()
            },
        ) {
            Ok(s) => s,
            Err(err) => {
                errors.push(format!("{rel}: parse error: {err}"));
                continue;
            }
        };

        // Pass 1: collect locally defined `--*` properties inside this module.
        let mut local_collector = TokenCollector {
            defined: HashSet::new(),
        };
        let _ = sheet.visit(&mut local_collector);

        // Pass 2: run AST governance rules (tokens, !important, composes, colors).
        let mut gov = GovernanceVisitor {
            rel_path: rel.clone(),
            global_tokens: &global_tokens,
            local_tokens: &local_collector.defined,
            errors: &mut errors,
            idents_may_be_colors: false,
        };
        let _ = sheet.visit(&mut gov);

        // Pass 3: checks that need whole selectors (scoping, radius+single-side border across rules).
        let report = selectors::inspect(&rel, &sheet.rules);
        errors.extend(report.errors);

        if let Err(err) = sheet.minify(MinifyOptions {
            targets: cfg.targets,
            ..Default::default()
        }) {
            errors.push(format!("{rel}: minify error: {err}"));
            continue;
        }

        let printed = match sheet.to_css(PrinterOptions {
            minify: true,
            targets: cfg.targets,
            ..Default::default()
        }) {
            Ok(p) => p,
            Err(err) => {
                errors.push(format!("{rel}: print error: {err}"));
                continue;
            }
        };

        inner_css.push_str(&printed.code);
        inner_css.push('\n');

        let mod_name = to_module_ident(stem);
        if let Some(prev) = module_origins.insert(mod_name.clone(), rel.clone()) {
            errors.push(format!(
                "{rel}: duplicate CSS module stem `{mod_name}` (already defined by {prev})"
            ));
            continue;
        }
        let entry = modules.entry(mod_name).or_default();
        if let Some(exports) = printed.exports {
            let mut origins: BTreeMap<String, String> = BTreeMap::new();
            for (orig, export) in exports.into_iter().collect::<BTreeMap<_, _>>() {
                if report.keyframes.contains(&orig) && !export.is_referenced {
                    errors.push(format!("{rel}: `@keyframes {orig}` is never used"));
                }
                if !report.names.contains(&orig) {
                    continue;
                }
                let const_name = to_screaming_snake(&orig);
                if let Some(prev) = origins.insert(const_name.clone(), orig.clone()) {
                    errors.push(format!(
                        "{rel}: classes `{prev}` and `{orig}` both become `{const_name}` in Rust — rename one"
                    ));
                    continue;
                }
                entry.insert(const_name, export.name);
                class_count += 1;
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    let bundle_css = if let Some(layer) = cfg.layer_name.as_deref() {
        format!("@layer {layer} {{\n{inner_css}}}\n")
    } else {
        inner_css
    };

    if let Some(limit) = cfg.max_css_bytes {
        if bundle_css.len() > limit {
            return Err(vec![format!(
                "CSS bundle size ({} B) exceeds configured budget ({limit} B)",
                bundle_css.len()
            )]);
        }
    }

    let mut styles_rs = String::from("// @generated by chamfer — do not edit by hand.\n");
    for (mod_name, classes) in &modules {
        styles_rs.push_str(&format!("pub(crate) mod {mod_name} {{\n"));
        for (const_name, hashed) in classes {
            styles_rs.push_str(&format!(
                "    pub(crate) const {const_name}: &str = \"{hashed}\";\n"
            ));
        }
        styles_rs.push_str("}\n");
    }

    let tokens_rs = if let Some(tokens_path) = &cfg.out_tokens_rs_path {
        let mut sorted_tokens: Vec<&String> = global_tokens.iter().collect();
        sorted_tokens.sort();
        let mut buf =
            String::from("// @generated by chamfer — do not edit by hand.\n#[allow(dead_code)]\n");
        for name in sorted_tokens {
            let trimmed = name.strip_prefix("--").unwrap_or(name.as_str());
            let const_name = to_screaming_snake(trimmed);
            buf.push_str(&format!("pub const {const_name}: &str = \"{name}\";\n"));
        }
        if fs::read_to_string(tokens_path).ok().as_deref() != Some(buf.as_str()) {
            if let Some(parent) = tokens_path.parent() {
                fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
            }
            fs::write(tokens_path, buf.as_bytes()).map_err(|e| vec![e.to_string()])?;
        }
        Some(buf)
    } else {
        None
    };

    let css_hash = fnv1a_12(bundle_css.as_bytes());

    let styles_rs_changed =
        fs::read_to_string(&cfg.out_rs_path).ok().as_deref() != Some(styles_rs.as_str());
    if styles_rs_changed {
        if let Some(parent) = cfg.out_rs_path.parent() {
            fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
        }
        fs::write(&cfg.out_rs_path, styles_rs.as_bytes()).map_err(|e| vec![e.to_string()])?;
    }

    if fs::read_to_string(&cfg.out_css_path).ok().as_deref() != Some(bundle_css.as_str()) {
        if let Some(parent) = cfg.out_css_path.parent() {
            fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
        }
        fs::write(&cfg.out_css_path, bundle_css.as_bytes()).map_err(|e| vec![e.to_string()])?;
    }

    if fs::read_to_string(&cfg.out_hash_path).ok().as_deref() != Some(css_hash.as_str()) {
        if let Some(parent) = cfg.out_hash_path.parent() {
            fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
        }
        fs::write(&cfg.out_hash_path, css_hash.as_bytes()).map_err(|e| vec![e.to_string()])?;
    }

    Ok(CompileOutput {
        css: bundle_css,
        css_hash,
        styles_rs,
        tokens_rs,
        module_count: module_files.len(),
        class_count,
        token_count: global_tokens.len(),
        styles_rs_changed,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

fn collect_client_js_files(
    root: &Path,
    dir: &Path,
    exclude_dirs: &[String],
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if !dir.exists() || is_excluded_dir(root, dir, exclude_dirs) {
        return Ok(());
    }
    let entries = fs::read_dir(dir)
        .map_err(|err| format!("failed to read directory {}: {err}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("failed to read dir entry: {err}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_client_js_files(root, &path, exclude_dirs, out)?;
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".client.js"))
        {
            out.push(path);
        }
    }
    Ok(())
}

fn strip_js_comments(js: &str) -> String {
    let bytes = js.as_bytes();
    let mut out = String::with_capacity(js.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn is_ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b == b'.'
}

fn contains_call(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut offset = 0;
    while let Some(pos) = haystack[offset..].find(needle) {
        let abs = offset + pos;
        let boundary_ok = abs == 0 || !is_ident_char(bytes[abs - 1]);
        if boundary_ok {
            return true;
        }
        offset = abs + needle.len();
    }
    false
}

fn lint_client_js(rel_path: &str, raw_js: &str, errors: &mut Vec<String>) {
    let clean = strip_js_comments(raw_js);
    if contains_call(&clean, "eval(") {
        errors.push(format!(
            "{rel_path}: `eval(` is disallowed in client JS (strict CSP)"
        ));
    }
    if contains_call(&clean, "new Function(") || contains_call(&clean, "Function(") {
        errors.push(format!(
            "{rel_path}: `Function(` / `new Function(` is disallowed in client JS (strict CSP)"
        ));
    }
    if clean.contains("attachShadow(") {
        errors.push(format!(
            "{rel_path}: `attachShadow(` is disallowed — use Light-DOM Custom Elements so chamfer styles and HTMX swaps work natively"
        ));
    }
}

pub fn compile_client_js(cfg: &ClientJsConfig) -> Result<ClientJsOutput, Vec<String>> {
    let start = Instant::now();
    let mut errors = Vec::new();

    if cfg.emit_cargo_directives {
        println!("cargo:rerun-if-changed={}", cfg.src_dir.display());
    }

    let mut js_files = Vec::new();
    if let Err(err) =
        collect_client_js_files(&cfg.src_dir, &cfg.src_dir, &cfg.exclude_dirs, &mut js_files)
    {
        errors.push(err);
    }
    js_files.sort();

    let mut bundle_js = String::from("\"use strict\";\n");
    let mut script_count = 0usize;
    for path in &js_files {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.client.js");
        let stem = file_name.strip_suffix(".client.js").unwrap_or(file_name);

        if let Some(allowed) = &cfg.include_stems {
            if !allowed.iter().any(|s| s == stem) {
                continue;
            }
        }
        script_count += 1;

        if cfg.emit_cargo_directives {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        let rel = path
            .strip_prefix(&cfg.src_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if cfg.require_paired_rs {
            let sibling_rs = path.with_file_name(format!("{stem}.rs"));
            if !sibling_rs.exists() {
                errors.push(format!(
                    "{rel}: orphan client JS (expected paired component file {})",
                    sibling_rs.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
        }

        let raw = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(err) => {
                errors.push(format!("{rel}: failed to read file: {err}"));
                continue;
            }
        };

        lint_client_js(&rel, &raw, &mut errors);

        bundle_js.push_str(&format!("(() => {{\n/* {rel} */\n{}\n}})();\n", raw.trim()));
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    if let Some(limit) = cfg.max_js_bytes {
        if bundle_js.len() > limit {
            return Err(vec![format!(
                "Client JS bundle size ({} B) exceeds configured budget ({limit} B)",
                bundle_js.len()
            )]);
        }
    }

    let js_hash = fnv1a_12(bundle_js.as_bytes());

    if fs::read_to_string(&cfg.out_js_path).ok().as_deref() != Some(bundle_js.as_str()) {
        if let Some(parent) = cfg.out_js_path.parent() {
            fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
        }
        fs::write(&cfg.out_js_path, bundle_js.as_bytes()).map_err(|e| vec![e.to_string()])?;
    }

    if fs::read_to_string(&cfg.out_hash_path).ok().as_deref() != Some(js_hash.as_str()) {
        if let Some(parent) = cfg.out_hash_path.parent() {
            fs::create_dir_all(parent).map_err(|e| vec![e.to_string()])?;
        }
        fs::write(&cfg.out_hash_path, js_hash.as_bytes()).map_err(|e| vec![e.to_string()])?;
    }

    Ok(ClientJsOutput {
        js: bundle_js,
        js_hash,
        script_count,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(name: &str) -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("chamfer-prod-{name}-{id}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        dir
    }

    fn base_cfg(root: &Path) -> CompileConfig {
        CompileConfig {
            src_dir: root.join("src"),
            token_css_files: vec![root.join("tokens.css")],
            out_css_path: root.join("out/forum-ui.bundle.css"),
            out_hash_path: root.join("out/forum-ui.bundle.hash"),
            out_rs_path: root.join("out/styles.rs"),
            out_tokens_rs_path: None,
            layer_name: Some("forum_ui".into()),
            targets: Targets::default(),
            max_css_bytes: None,
            exclude_dirs: Vec::new(),
            require_paired_rs: true,
            emit_cargo_directives: false,
        }
    }

    #[test]
    fn valid_module_compiles_clean_names_layer_and_stable_hash() {
        let root = temp_dir("valid");
        fs::write(
            root.join("tokens.css"),
            ":root { --bg-surface: #fff; --text: #111; }",
        )
        .unwrap();
        fs::write(root.join("src/thread_row.rs"), "").unwrap();
        fs::write(
            root.join("src/thread_row.module.css"),
            ".row { padding: 12px; background: var(--bg-surface); color: var(--text); }",
        )
        .unwrap();

        let cfg = base_cfg(&root);
        let first = compile_styles(&cfg).expect("valid module must compile");
        assert!(first.styles_rs_changed);
        assert!(first.css.starts_with("@layer forum_ui {"));
        assert!(first.styles_rs.contains("thread_row_"));
        assert!(!first.styles_rs.contains("-module_"));

        fs::write(
            root.join("src/thread_row.module.css"),
            ".row { padding: 18px; background: var(--bg-surface); color: var(--text); }",
        )
        .unwrap();
        let second = compile_styles(&cfg).expect("css value edit must compile");
        assert!(!second.styles_rs_changed);
        assert_ne!(first.css_hash, second.css_hash);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_unknown_token_and_allows_local_token() {
        let root = temp_dir("tokens");
        fs::write(root.join("tokens.css"), ":root { --text: #111; }").unwrap();
        fs::write(root.join("src/card.rs"), "").unwrap();
        fs::write(
            root.join("src/card.module.css"),
            ".card { color: var(--does-not-exist); }",
        )
        .unwrap();

        let errs = compile_styles(&base_cfg(&root)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("--does-not-exist")));

        fs::write(
            root.join("src/card.module.css"),
            ".card { --local-gap: 8px; gap: var(--local-gap); color: var(--text); }",
        )
        .unwrap();
        compile_styles(&base_cfg(&root)).expect("local token must be allowed");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_important_and_hardcoded_colors_but_allows_transparent() {
        let root = temp_dir("gov");
        fs::write(root.join("tokens.css"), ":root { --text: #111; }").unwrap();
        fs::write(root.join("src/btn.rs"), "").unwrap();
        fs::write(
            root.join("src/btn.module.css"),
            ".btn { color: #ff0000 !important; background: transparent; }",
        )
        .unwrap();

        let errs = compile_styles(&base_cfg(&root)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("!important")));
        assert!(errs.iter().any(|e| e.contains("hardcoded color literal")));

        fs::write(
            root.join("src/btn.module.css"),
            ".btn { color: currentColor; background: transparent; }",
        )
        .unwrap();
        compile_styles(&base_cfg(&root)).expect("currentColor and transparent allowed");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_border_radius_with_single_side_border_inside_media_query() {
        let root = temp_dir("media");
        fs::write(root.join("tokens.css"), ":root { --border: #ccc; }").unwrap();
        fs::write(root.join("src/box.rs"), "").unwrap();
        fs::write(
            root.join("src/box.module.css"),
            "@media (min-width: 600px) { .card { border-radius: 10px; border-top: 1px solid var(--border); } }",
        )
        .unwrap();

        let errs = compile_styles(&base_cfg(&root)).unwrap_err();
        assert!(errs
            .iter()
            .any(|e| e.contains("border-radius") && e.contains("border-top")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_disallowed_global_composes_and_orphan() {
        let root = temp_dir("syntax");
        fs::write(root.join("tokens.css"), ":root { --text: #111; }").unwrap();
        fs::write(
            root.join("src/orphan.module.css"),
            ".a { composes: b; }\n:global(.leak) { color: var(--text); }",
        )
        .unwrap();

        let errs = compile_styles(&base_cfg(&root)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("orphan CSS module")));
        assert!(errs.iter().any(|e| e.contains("composes:")));
        assert!(errs.iter().any(|e| e.contains("disallowed `:global(")));
        let _ = fs::remove_dir_all(&root);
    }

    fn base_js_cfg(root: &Path) -> ClientJsConfig {
        ClientJsConfig {
            src_dir: root.join("src"),
            out_js_path: root.join("out/forum-ui.bundle.js"),
            out_hash_path: root.join("out/forum-ui.bundle.js.hash"),
            max_js_bytes: None,
            include_stems: None,
            exclude_dirs: Vec::new(),
            require_paired_rs: true,
            emit_cargo_directives: false,
        }
    }

    #[test]
    fn valid_client_js_compiles_to_iife_with_stable_hash() {
        let root = temp_dir("js-valid");
        fs::write(root.join("src/modal.rs"), "").unwrap();
        fs::write(
            root.join("src/modal.client.js"),
            "class FsModal extends HTMLElement {}\ncustomElements.define('fs-modal', FsModal);\n",
        )
        .unwrap();

        let out = compile_client_js(&base_js_cfg(&root)).expect("valid client js must compile");
        assert_eq!(out.script_count, 1);
        assert_eq!(out.js_hash.len(), 12);
        assert!(out.js.starts_with("\"use strict\";\n"));
        assert!(out.js.contains("(() => {"));
        assert!(out.js.contains("customElements.define('fs-modal'"));

        let out2 = compile_client_js(&base_js_cfg(&root)).expect("stable recompile");
        assert_eq!(out.js_hash, out2.js_hash);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_orphan_client_js() {
        let root = temp_dir("js-orphan");
        fs::write(
            root.join("src/lonely.client.js"),
            "customElements.define('fs-lonely', class extends HTMLElement {});\n",
        )
        .unwrap();

        let errs = compile_client_js(&base_js_cfg(&root)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("orphan client JS")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_eval_function_and_attach_shadow_in_client_js() {
        let root = temp_dir("js-ban");
        fs::write(root.join("src/bad.rs"), "").unwrap();
        fs::write(
            root.join("src/bad.client.js"),
            "eval('1');\nconst f = new Function('return 1');\nthis.attachShadow({ mode: 'open' });\n",
        )
        .unwrap();

        let errs = compile_client_js(&base_js_cfg(&root)).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("eval(")));
        assert!(errs.iter().any(|e| e.contains("Function(")));
        assert!(errs.iter().any(|e| e.contains("attachShadow(")));
        let _ = fs::remove_dir_all(&root);
    }

    fn compile_one(name: &str, css: &str) -> Result<CompileOutput, Vec<String>> {
        let root = temp_dir(name);
        fs::write(
            root.join("tokens.css"),
            ":root { --text: #111; --line: #ccc; --a: 0.5; --w: 1px; }",
        )
        .unwrap();
        fs::write(root.join("src/m.rs"), "").unwrap();
        fs::write(root.join("src/m.module.css"), css).unwrap();
        let result = compile_styles(&base_cfg(&root));
        let _ = fs::remove_dir_all(&root);
        result
    }

    #[track_caller]
    fn assert_rejected(css: &str, expected: &str) {
        let errs = compile_one("rejected", css).expect_err(css);
        assert!(errs.iter().any(|e| e.contains(expected)), "{css}: {errs:?}");
    }

    #[track_caller]
    fn assert_accepted(css: &str) -> CompileOutput {
        compile_one("accepted", css).unwrap_or_else(|errs| panic!("{css}: {errs:?}"))
    }

    #[test]
    fn rejects_class_names_that_share_a_rust_constant() {
        for css in [
            ".is-active { gap: 1px; } .is_active { gap: 2px; }",
            ".isActive { gap: 1px; } .is-active { gap: 2px; }",
        ] {
            assert_rejected(css, "both become `IS_ACTIVE`");
        }
        assert_accepted(".tab { gap: 1px; } .tabActive { gap: 2px; } .tab:hover { gap: 3px; }");
    }

    #[test]
    fn keyframes_need_no_rust_constant_but_must_be_used() {
        let out = assert_accepted(
            "@keyframes spin { to { rotate: 360deg; } } .a { animation: spin 1s infinite; }",
        );
        assert_eq!(out.class_count, 1);
        assert!(!out.styles_rs.contains("SPIN"));
        assert_rejected(
            "@keyframes spin { to { rotate: 360deg; } } .a { gap: 1px; }",
            "`@keyframes spin` is never used",
        );
    }

    #[test]
    fn rejects_selectors_that_reach_outside_the_module() {
        for css in [
            "a { color: var(--text); }",
            "* { margin: 0; }",
            ".a { gap: 1px; } .a, h2 { margin: 0; }",
            "@media (min-width: 1px) { h2 { margin: 0; } }",
            ":root { --local: 1px; }",
            "p:not(.a) { margin: 0; }",
            ":global([data-theme=\"dark\"]) { gap: 1px; }",
        ] {
            assert_rejected(css, "no local class");
        }
        assert_rejected(
            ":global([data-theme=\"dark\"] .legacy) .a { gap: 1px; }",
            "disallowed `:global(",
        );
        for css in [
            ".a a { color: var(--text); }",
            ".a { & > a { color: var(--text); } h2 { margin: 0; } &:hover { gap: 1px; } }",
            ":global([data-theme=\"dark\"]) .a:hover { gap: 1px; }",
            ":is(.a, .b) { gap: 1px; }",
        ] {
            assert_accepted(css);
        }
    }

    #[test]
    fn rejects_colors_hidden_in_functions_and_unparsed_values() {
        for css in [
            ".a { color: color-mix(in oklch, red, var(--text)); }",
            ".a { color: color-mix(in oklch, #f00 20%, var(--text)); }",
            ".a { color: rgb(255 0 0 / var(--a)); }",
            ".a { color: hsl(0 100% 50% / var(--a)); }",
            ".a { color: oklch(0.7 0.1 20 / var(--a)); }",
            ".a { color: light-dark(red, var(--text)); }",
            ".a { border: var(--w) solid red; }",
            ".a { --tone: red; color: var(--tone); }",
        ] {
            assert_rejected(css, "hardcoded color literal");
        }
        for css in [
            ".a { color: color-mix(in oklch, var(--text) 20%, transparent); }",
            ".a { color: rgb(from var(--text) r g b / 50%); }",
            ".a { color: light-dark(var(--text), var(--line)); }",
            ".a { border: var(--w) solid var(--line); }",
            "@media (forced-colors: active) { .a { border: 1px solid CanvasText; } }",
            ".a { width: calc(100% - var(--w)); transition: color var(--a) ease; }",
        ] {
            assert_accepted(css);
        }
    }

    #[test]
    fn rejects_radius_with_single_side_border_across_blocks() {
        let line = "1px solid var(--line)";
        for css in [
            format!(".a {{ border-radius: 8px; }} .a {{ border-top: {line}; }}"),
            format!(".a {{ border-radius: 8px; }} @media (min-width: 1px) {{ .a {{ border-top: {line}; }} }}"),
            format!(".a {{ border-radius: 8px; @media (min-width: 1px) {{ border-top: {line}; }} }}"),
            format!(".a {{ border-radius: 8px; &:hover {{ border-top: {line}; }} }}"),
            format!(".a {{ border-radius: 8px; }} .a.b {{ border-top: {line}; }}"),
            format!(".a::before {{ border-radius: 8px; border-top: {line}; }}"),
        ] {
            assert_rejected(&css, "combines `border-radius` with single-side border (border-top)");
        }
        for css in [
            format!(".a {{ border-radius: 8px; }} .b {{ border-top: {line}; }}"),
            format!(".a {{ border-radius: 8px; }} .a .b {{ border-top: {line}; }}"),
            format!(".a {{ border-radius: 8px; }} .a::before {{ border-top: {line}; }}"),
            format!(".a {{ border-radius: 0; border-top: {line}; }}"),
            format!(".a {{ border-radius: 8px; border: {line}; }}"),
        ] {
            assert_accepted(&css);
        }
    }

    #[test]
    fn rejects_composes_however_it_is_spaced() {
        assert_rejected(
            ".b { gap: 1px; } .a { composes : b; }",
            "`composes:` is disallowed",
        );
    }

    #[test]
    fn reports_an_unknown_token_once() {
        let errs = compile_one("once", ".a { gap: var(--nope); }").unwrap_err();
        assert_eq!(errs.len(), 1, "{errs:?}");
    }

    #[test]
    fn lowers_nesting_and_range_queries_for_older_targets() {
        let root = temp_dir("targets");
        fs::write(root.join("tokens.css"), ":root { --ink: #111; }").unwrap();
        fs::write(root.join("src/card.rs"), "").unwrap();
        fs::write(
            root.join("src/card.module.css"),
            ".card { color: var(--ink); & .title { font-weight: 700; } }\n@media (width <= 720px) { .card { padding: 8px; } }",
        )
        .unwrap();

        let mut cfg = base_cfg(&root);
        cfg.targets = Targets::from(Browsers {
            chrome: Some(90 << 16),
            safari: Some(15 << 16),
            ..Default::default()
        });
        let out = compile_styles(&cfg).expect("lowering must succeed");
        assert!(
            !out.css.contains("width<="),
            "range query should lower: {}",
            out.css
        );
        assert!(
            out.css.contains("max-width:720px"),
            "expected max-width: {}",
            out.css
        );
        assert!(
            !out.css.contains("& "),
            "nesting should flatten: {}",
            out.css
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn emits_typed_tokens_rs_and_keeps_it_stable() {
        let root = temp_dir("tokens-rs");
        fs::write(
            root.join("tokens.css"),
            ":root { --bg-surface: #fff; --site-accent: #1e4d6b; }",
        )
        .unwrap();
        fs::write(root.join("src/box.rs"), "").unwrap();
        fs::write(
            root.join("src/box.module.css"),
            ".box { color: var(--site-accent); }",
        )
        .unwrap();

        let mut cfg = base_cfg(&root);
        let tokens_path = root.join("out/tokens.rs");
        cfg.out_tokens_rs_path = Some(tokens_path.clone());
        let out = compile_styles(&cfg).expect("compile with tokens.rs");
        let generated = out.tokens_rs.expect("tokens_rs returned");
        assert!(generated.contains("pub const BG_SURFACE: &str = \"--bg-surface\";"));
        assert!(generated.contains("pub const SITE_ACCENT: &str = \"--site-accent\";"));
        assert!(tokens_path.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn enforces_css_and_js_bundle_budgets() {
        let root = temp_dir("budgets");
        fs::write(root.join("tokens.css"), ":root { --ink: #111; }").unwrap();
        fs::write(root.join("src/panel.rs"), "").unwrap();
        fs::write(
            root.join("src/panel.module.css"),
            ".panel { color: var(--ink); padding: 16px; }",
        )
        .unwrap();
        fs::write(
            root.join("src/panel.client.js"),
            "customElements.define('ck-p', class extends HTMLElement {});\n",
        )
        .unwrap();

        let mut css_cfg = base_cfg(&root);
        css_cfg.max_css_bytes = Some(10);
        let errs = compile_styles(&css_cfg).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("exceeds configured budget")));

        let mut js_cfg = base_js_cfg(&root);
        js_cfg.max_js_bytes = Some(10);
        let js_errs = compile_client_js(&js_cfg).unwrap_err();
        assert!(js_errs
            .iter()
            .any(|e| e.contains("exceeds configured budget")));

        css_cfg.max_css_bytes = Some(4096);
        compile_styles(&css_cfg).expect("under css budget");
        js_cfg.max_js_bytes = Some(4096);
        compile_client_js(&js_cfg).expect("under js budget");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn scopes_duplicate_keyframes_across_modules() {
        let root = temp_dir("keyframes");
        fs::write(root.join("tokens.css"), ":root { --ink: #111; }").unwrap();
        fs::write(root.join("src/alpha.rs"), "").unwrap();
        fs::write(
            root.join("src/alpha.module.css"),
            "@keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }\n.box { animation: fadeIn 1s ease; }",
        )
        .unwrap();
        fs::write(root.join("src/beta.rs"), "").unwrap();
        fs::write(
            root.join("src/beta.module.css"),
            "@keyframes fadeIn { from { opacity: 0.2; } to { opacity: 1; } }\n.box { animation: fadeIn 2s ease; }",
        )
        .unwrap();

        let out = compile_styles(&base_cfg(&root)).expect("keyframes must compile");
        let keyframes_count = out.css.matches("@keyframes ").count();
        assert_eq!(
            keyframes_count, 2,
            "expected 2 scoped keyframes: {}",
            out.css
        );
        assert!(
            out.css.contains("alpha_"),
            "expected alpha-scoped keyframe: {}",
            out.css
        );
        assert!(
            out.css.contains("beta_"),
            "expected beta-scoped keyframe: {}",
            out.css
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn compile_client_js_filters_by_include_stems() {
        let root = temp_dir("js-filter");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/alpha.rs"), "").unwrap();
        fs::write(root.join("src/alpha.client.js"), "console.log('alpha');").unwrap();
        fs::write(root.join("src/beta.rs"), "").unwrap();
        fs::write(root.join("src/beta.client.js"), "console.log('beta');").unwrap();

        let cfg = ClientJsConfig {
            src_dir: root.join("src"),
            out_js_path: root.join("out.js"),
            out_hash_path: root.join("out.hash"),
            include_stems: Some(vec!["alpha".into()]),
            ..Default::default()
        };
        let out = compile_client_js(&cfg).expect("filtered js compile");
        assert!(out.js.contains("alpha.client.js"));
        assert!(!out.js.contains("beta.client.js"));
        assert_eq!(out.script_count, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn compile_styles_respects_exclude_dirs() {
        let root = temp_dir("css-exclude-dirs");
        fs::create_dir_all(root.join("src/public")).unwrap();
        fs::create_dir_all(root.join("src/admin/sub")).unwrap();
        fs::write(root.join("tokens.css"), ":root { --bg: #fff; }").unwrap();
        fs::write(root.join("src/public/card.rs"), "").unwrap();
        fs::write(
            root.join("src/public/card.module.css"),
            ".card { background: var(--bg); }",
        )
        .unwrap();
        fs::write(root.join("src/admin/sub/panel.rs"), "").unwrap();
        fs::write(
            root.join("src/admin/sub/panel.module.css"),
            ".panel { background: var(--bg); }",
        )
        .unwrap();

        let cfg = CompileConfig {
            src_dir: root.join("src"),
            token_css_files: vec![root.join("tokens.css")],
            out_css_path: root.join("out.css"),
            out_hash_path: root.join("out.hash"),
            out_rs_path: root.join("styles.rs"),
            exclude_dirs: vec!["admin".into()],
            ..Default::default()
        };
        let out = compile_styles(&cfg).expect("excluded css compile");
        assert!(out.css.contains("card_"));
        assert!(!out.css.contains("panel_"));
        assert_eq!(out.module_count, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn compile_client_js_respects_exclude_dirs() {
        let root = temp_dir("js-exclude-dirs");
        fs::create_dir_all(root.join("src/public")).unwrap();
        fs::create_dir_all(root.join("src/admin/sub")).unwrap();
        fs::write(root.join("src/public/widget.rs"), "").unwrap();
        fs::write(
            root.join("src/public/widget.client.js"),
            "console.log('pub');",
        )
        .unwrap();
        fs::write(root.join("src/admin/sub/editor.rs"), "").unwrap();
        fs::write(
            root.join("src/admin/sub/editor.client.js"),
            "console.log('adm');",
        )
        .unwrap();

        let cfg = ClientJsConfig {
            src_dir: root.join("src"),
            out_js_path: root.join("out.js"),
            out_hash_path: root.join("out.hash"),
            exclude_dirs: vec!["admin".into()],
            ..Default::default()
        };
        let out = compile_client_js(&cfg).expect("excluded js compile");
        assert!(out.js.contains("widget.client.js"));
        assert!(!out.js.contains("editor.client.js"));
        assert_eq!(out.script_count, 1);
        let _ = fs::remove_dir_all(&root);
    }
}
