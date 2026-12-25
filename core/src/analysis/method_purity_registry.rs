// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};

#[derive(Debug, Default)]
pub struct MethodPurityRegistry {
    pure_methods: BTreeSet<(String, String)>,
}

impl MethodPurityRegistry {
    #[must_use]
    pub fn new(pure_methods: BTreeSet<(String, String)>) -> Self {
        Self { pure_methods }
    }

    #[must_use]
    pub fn is_known_pure_method(&self, type_name: &str, method: &str) -> bool {
        self.pure_methods
            .contains(&(type_name.to_string(), method.to_string()))
    }
}
