// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

use crate::traits::grip_report::GripReport;
use crate::traits::render_failure::RenderFailure;

pub trait ReportRenderer {
    fn render(&self, report: &GripReport) -> Result<String, RenderFailure>;
}
