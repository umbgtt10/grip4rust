// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use grip::analysis::method_purity_registry::MethodPurityRegistry;

#[test]
fn is_known_pure_method_unknown_type_returns_false() {
    // Arrange
    let method_purity = MethodPurityRegistry::default();

    // Act
    let result = method_purity.is_known_pure_method("NeverSeen", "len");

    // Assert
    assert!(
        !result,
        "a type with no registered methods is never trusted"
    );
}
