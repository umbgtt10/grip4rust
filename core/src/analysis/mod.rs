// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

pub mod collector;
pub mod function_info;
pub mod function_purity;
pub mod hidden_dep_finder;
pub mod inline_module;
pub mod item_classifier;
pub mod item_counts;
pub mod known_std_value_types;
pub mod method_purity_registry;
pub mod method_purity_registry_builder;
pub mod source_file;
pub mod struct_registry;
pub mod transitive_value_type_resolver;
pub mod type_path_segments;
pub mod visibility_level;
pub mod walk_failure;
