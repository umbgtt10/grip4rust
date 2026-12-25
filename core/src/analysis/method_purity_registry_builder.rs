// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::analysis::function_purity::FunctionPurity;
use crate::analysis::hidden_dep_finder::HiddenDepFinder;
use crate::analysis::inline_module::InlineModule;
use crate::analysis::item_classifier::ItemClassifier;
use crate::analysis::method_purity_registry::MethodPurityRegistry;
use crate::analysis::source_file::SourceFile;
use crate::analysis::struct_registry::StructRegistry;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use syn::visit::Visit;
use syn::{ImplItem, ImplItemFn, Item, ItemImpl, Safety, parse_file};

#[derive(Debug, Default)]
pub struct MethodPurityRegistryBuilder {
    pure_methods: BTreeSet<(String, String)>,
}

impl MethodPurityRegistryBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn build(
        mut self,
        files: &[SourceFile],
        struct_registry: &StructRegistry,
    ) -> MethodPurityRegistry {
        let no_nested_trust = MethodPurityRegistry::default();
        for file in files {
            if let Ok(syntax) = parse_file(&file.source) {
                for item in &syntax.items {
                    self.visit_top_level_item(item, struct_registry, &no_nested_trust);
                }
            }
        }
        MethodPurityRegistry::new(self.pure_methods)
    }

    fn has_pure_signature(method: &ImplItemFn) -> bool {
        !FunctionPurity::has_mut_param(&method.sig)
            && !FunctionPurity::is_unit_return(&method.sig)
            && !matches!(method.sig.safety, Safety::Unsafe(_))
            && !FunctionPurity::has_unsafe_block(&method.block)
            && !FunctionPurity::has_io_call(&method.block)
    }

    fn record_impl(
        &mut self,
        item_impl: &ItemImpl,
        struct_registry: &StructRegistry,
        no_nested_trust: &MethodPurityRegistry,
    ) {
        if item_impl.trait_.is_some() {
            return;
        }
        let type_name = StructRegistry::self_ty_name(&item_impl.self_ty);
        let concrete_fields = struct_registry.concrete_fields_of(&type_name);
        for item in &item_impl.items {
            if let ImplItem::Fn(method) = item {
                self.record_method(
                    &type_name,
                    method,
                    struct_registry,
                    no_nested_trust,
                    &concrete_fields,
                );
            }
        }
    }

    fn record_method(
        &mut self,
        type_name: &str,
        method: &ImplItemFn,
        struct_registry: &StructRegistry,
        no_nested_trust: &MethodPurityRegistry,
        concrete_fields: &BTreeMap<String, String>,
    ) {
        if ItemClassifier::has_test_attr(&method.attrs) || !Self::has_pure_signature(method) {
            return;
        }
        let mut finder = HiddenDepFinder::new(struct_registry, no_nested_trust);
        finder.set_concrete_fields(concrete_fields.clone());
        finder.visit_block(&method.block);
        if finder.count() == 0 {
            self.pure_methods
                .insert((type_name.to_string(), method.sig.ident.to_string()));
        }
    }

    fn visit_top_level_item(
        &mut self,
        item: &Item,
        struct_registry: &StructRegistry,
        no_nested_trust: &MethodPurityRegistry,
    ) {
        match item {
            Item::Impl(item_impl) if !ItemClassifier::has_test_attr(&item_impl.attrs) => {
                self.record_impl(item_impl, struct_registry, no_nested_trust);
            }
            Item::Mod(item_mod) if !ItemClassifier::has_test_attr(&item_mod.attrs) => {
                for inner in InlineModule::new(item_mod).items() {
                    self.visit_top_level_item(inner, struct_registry, no_nested_trust);
                }
            }
            _ => {}
        }
    }
}
