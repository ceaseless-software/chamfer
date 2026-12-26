use lightningcss::{
    declaration::DeclarationBlock,
    printer::PrinterOptions,
    properties::Property,
    rules::{CssRule, CssRuleList},
    selector::{Combinator, Component, PseudoClass, Selector},
};
use std::collections::{BTreeMap, BTreeSet};

use crate::{is_border_radius, is_single_side_border};

#[derive(Debug, Default)]
pub(crate) struct SelectorReport {
    pub names: BTreeSet<String>,
    pub keyframes: BTreeSet<String>,
    pub errors: Vec<String>,
}

/// The element a rule styles: the classes on its rightmost compound, plus any pseudo-element.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Subject {
    classes: BTreeSet<String>,
    pseudo: String,
}

#[derive(Debug, Default)]
struct BorderFacts {
    has_radius: bool,
    sides: BTreeSet<&'static str>,
}

struct Walker<'a> {
    rel_path: &'a str,
    report: SelectorReport,
    borders: BTreeMap<Subject, BorderFacts>,
}

pub(crate) fn inspect(rel_path: &str, rules: &CssRuleList<'_>) -> SelectorReport {
    let mut walker = Walker {
        rel_path,
        report: SelectorReport::default(),
        borders: BTreeMap::new(),
    };
    walker.walk(rules, &[]);
    walker.check_borders();
    walker.report
}

impl Walker<'_> {
    fn walk(&mut self, rules: &CssRuleList<'_>, parents: &[Subject]) {
        for rule in &rules.0 {
            match rule {
                CssRule::Style(style) => self.walk_style(style, parents),
                CssRule::Nesting(nesting) => self.walk_style(&nesting.style, parents),
                CssRule::NestedDeclarations(nested) => {
                    self.record_borders(&nested.declarations, parents)
                }
                CssRule::Media(rule) => self.walk(&rule.rules, parents),
                CssRule::Supports(rule) => self.walk(&rule.rules, parents),
                CssRule::Container(rule) => self.walk(&rule.rules, parents),
                CssRule::LayerBlock(rule) => self.walk(&rule.rules, parents),
                CssRule::Scope(rule) => self.walk(&rule.rules, parents),
                CssRule::StartingStyle(rule) => self.walk(&rule.rules, parents),
                CssRule::MozDocument(rule) => self.walk(&rule.rules, parents),
                CssRule::Keyframes(rule) => {
                    if let lightningcss::rules::keyframes::KeyframesName::Ident(name) = &rule.name {
                        self.report.keyframes.insert(name.0.to_string());
                    }
                }
                _ => {}
            }
        }
    }

    fn walk_style(
        &mut self,
        style: &lightningcss::rules::style::StyleRule<'_>,
        parents: &[Subject],
    ) {
        let mut subjects = Vec::new();
        for selector in &style.selectors.0 {
            self.collect_names(selector);
            if parents.is_empty() && !is_scoped(selector) {
                self.report.errors.push(format!(
                    "{}: selector `{}` has no local class, so it would style the whole site — add a class from this module",
                    self.rel_path,
                    describe(selector)
                ));
            }
            subjects.extend(subjects_of(selector, parents));
        }
        self.record_borders(&style.declarations, &subjects);
        self.walk(&style.rules, &subjects);
    }

    fn collect_names(&mut self, selector: &Selector<'_>) {
        for component in selector.iter_raw_match_order() {
            match component {
                Component::Class(name) | Component::ID(name) => {
                    self.report.names.insert(name.0.to_string());
                }
                Component::NonTSPseudoClass(PseudoClass::Global { selector }) => {
                    self.check_global(selector)
                }
                Component::NonTSPseudoClass(PseudoClass::Local { selector }) => {
                    self.collect_names(selector)
                }
                Component::Negation(list)
                | Component::Is(list)
                | Component::Where(list)
                | Component::Any(_, list)
                | Component::Has(list) => list.iter().for_each(|s| self.collect_names(s)),
                Component::NthOf(nth) => nth.selectors().iter().for_each(|s| self.collect_names(s)),
                Component::Slotted(inner) | Component::Host(Some(inner)) => {
                    self.collect_names(inner)
                }
                _ => {}
            }
        }
    }

    fn check_global(&mut self, selector: &Selector<'_>) {
        let theme_only = selector.iter_raw_match_order().all(|component| {
            matches!(
                component,
                Component::Root
                    | Component::Combinator(_)
                    | Component::AttributeInNoNamespaceExists { .. }
                    | Component::AttributeInNoNamespace { .. }
            )
        });
        if !theme_only {
            self.report.errors.push(format!(
                "{}: disallowed `:global({})` — it may only match `:root` or theme attributes, not other elements or classes",
                self.rel_path,
                describe(selector)
            ));
        }
    }

    fn record_borders(&mut self, decls: &DeclarationBlock<'_>, subjects: &[Subject]) {
        let mut has_radius = false;
        let mut squares_corners = false;
        let mut sides = BTreeSet::new();
        for prop in decls
            .declarations
            .iter()
            .chain(decls.important_declarations.iter())
        {
            if is_border_radius(prop) {
                let zero = prop
                    .value_to_css_string(PrinterOptions::default())
                    .is_ok_and(|value| value == "0");
                has_radius |= !zero;
                squares_corners |= zero && matches!(prop, Property::BorderRadius(..));
            }
            sides.extend(is_single_side_border(prop));
        }
        if squares_corners && !has_radius {
            sides.clear();
        }
        if !has_radius && sides.is_empty() {
            return;
        }
        for subject in subjects {
            let facts = self.borders.entry(subject.clone()).or_default();
            facts.has_radius |= has_radius;
            facts.sides.extend(&sides);
        }
    }

    fn check_borders(&mut self) {
        for (bordered, facts) in &self.borders {
            if facts.sides.is_empty() {
                continue;
            }
            let rounded = self.borders.iter().any(|(other, other_facts)| {
                other_facts.has_radius
                    && other.pseudo == bordered.pseudo
                    && (other.classes.is_subset(&bordered.classes)
                        || bordered.classes.is_subset(&other.classes))
            });
            if rounded {
                let sides: Vec<_> = facts.sides.iter().copied().collect();
                let classes: Vec<_> = bordered.classes.iter().map(String::as_str).collect();
                self.report.errors.push(format!(
                    "{}: `{}{}` combines `border-radius` with single-side border ({}) — use a uniform border or inset pseudo-element",
                    self.rel_path,
                    classes.join(""),
                    bordered.pseudo,
                    sides.join(", ")
                ));
            }
        }
    }
}

fn describe(selector: &Selector<'_>) -> String {
    use lightningcss::traits::ToCss;
    selector
        .to_css_string(PrinterOptions::default())
        .unwrap_or_else(|_| format!("{selector:?}"))
}

fn is_scoped(selector: &Selector<'_>) -> bool {
    selector
        .iter_raw_match_order()
        .any(|component| match component {
            Component::Class(_) | Component::ID(_) => true,
            Component::Is(list) | Component::Where(list) | Component::Any(_, list) => {
                list.iter().all(is_scoped)
            }
            Component::NonTSPseudoClass(PseudoClass::Local { selector }) => is_scoped(selector),
            _ => false,
        })
}

fn subjects_of(selector: &Selector<'_>, parents: &[Subject]) -> Vec<Subject> {
    let mut classes = BTreeSet::new();
    let mut pseudo = String::new();
    let mut nests = false;
    let mut iter = selector.iter();
    loop {
        for component in iter.by_ref() {
            match component {
                Component::Class(name) => {
                    classes.insert(format!(".{}", name.0));
                }
                Component::Nesting => nests = true,
                Component::PseudoElement(element) => pseudo.push_str(&format!("::{element:?}")),
                _ => {}
            }
        }
        // `.a::before` is stored as two compounds joined by a dummy combinator.
        if iter.next_sequence() != Some(Combinator::PseudoElement) {
            break;
        }
    }
    if nests && !parents.is_empty() {
        return parents
            .iter()
            .map(|parent| Subject {
                classes: parent.classes.union(&classes).cloned().collect(),
                pseudo: pseudo.clone(),
            })
            .collect();
    }
    if classes.is_empty() {
        classes.insert(describe(selector));
    }
    vec![Subject { classes, pseudo }]
}
